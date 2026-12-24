//! Screen capture, primarily via the DXGI Desktop Duplication API.
//!
//! `DxgiCapturer` lazily initializes the duplication (so it can be created on a
//! host without an interactive desktop without failing); construction of the
//! session itself happens on the first `grab()` call.

use teasup_common::{Error, Result};
use teasup_video::BgraFrame;

/// A screen capturer that can produce a BGRA frame on demand.
pub trait Capturer {
    /// Grab the next frame, waiting up to `timeout_ms` for an update.
    fn grab(&mut self, timeout_ms: u32) -> Result<BgraFrame>;
    /// Frame dimensions (width, height) if known.
    fn dimensions(&self) -> Option<(u32, u32)>;
}

#[cfg(windows)]
mod dxgi {
    use super::*;
    use windows::core::Interface;
    use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_UNKNOWN;
    use windows::Win32::Graphics::Direct3D11::D3D11_SDK_VERSION;
    use windows::Win32::Graphics::Direct3D11::{
        D3D11CreateDevice, ID3D11Device, ID3D11DeviceContext, ID3D11Texture2D, D3D11_CPU_ACCESS_READ,
        D3D11_CPU_ACCESS_WRITE, D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_MAPPED_SUBRESOURCE, D3D11_MAP_READ,
        D3D11_TEXTURE2D_DESC, D3D11_USAGE_STAGING,
    };
    use windows::Win32::Graphics::Dxgi::{
        CreateDXGIFactory1, IDXGIFactory1, IDXGIOutput1, IDXGIOutputDuplication, IDXGIResource,
        DXGI_ERROR_ACCESS_LOST, DXGI_ERROR_WAIT_TIMEOUT, DXGI_OUTDUPL_FRAME_INFO,
    };

    pub struct DxgiCapturer {
        dupl: Option<IDXGIOutputDuplication>,
        device: Option<ID3D11Device>,
        context: Option<ID3D11DeviceContext>,
        staging: Option<ID3D11Texture2D>,
        width: Option<u32>,
        height: Option<u32>,
    }

    impl DxgiCapturer {
        pub fn new() -> Self {
            Self {
                dupl: None,
                device: None,
                context: None,
                staging: None,
                width: None,
                height: None,
            }
        }

        fn ensure_init(&mut self) -> Result<()> {
            if self.dupl.is_some() {
                return Ok(());
            }
            unsafe {
                let factory: IDXGIFactory1 =
                    CreateDXGIFactory1().map_err(|e| Error::Internal(format!("CreateDXGIFactory1: {e}")))?;
                let adapter1 = factory
                    .EnumAdapters1(0)
                    .map_err(|e| Error::Internal(format!("EnumAdapters1: {e}")))?;
                let adapter: windows::Win32::Graphics::Dxgi::IDXGIAdapter = adapter1
                    .cast()
                    .map_err(|e| Error::Internal(format!("adapter cast: {e}")))?;
                let output = adapter
                    .EnumOutputs(0)
                    .map_err(|e| Error::Internal(format!("EnumOutputs: {e}")))?;
                let output1: IDXGIOutput1 = output
                    .cast()
                    .map_err(|e| Error::Internal(format!("IDXGIOutput1: {e}")))?;

                let mut device: Option<ID3D11Device> = None;
                let mut context: Option<ID3D11DeviceContext> = None;
                D3D11CreateDevice(
                    Some(&adapter),
                    D3D_DRIVER_TYPE_UNKNOWN,
                    windows::Win32::Foundation::HMODULE(std::ptr::null_mut()),
                    D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                    None,
                    D3D11_SDK_VERSION,
                    Some(&mut device),
                    None,
                    Some(&mut context),
                )
                .map_err(|e| Error::Internal(format!("D3D11CreateDevice: {e}")))?;
                let device = device.ok_or_else(|| Error::Internal("no D3D device".into()))?;
                let context = context.ok_or_else(|| Error::Internal("no D3D context".into()))?;

                let dupl = output1
                    .DuplicateOutput(&device)
                    .map_err(|e| Error::Internal(format!("DuplicateOutput: {e}")))?;
                let desc = dupl.GetDesc();
                let width = desc.ModeDesc.Width;
                let height = desc.ModeDesc.Height;

                // Staging texture to read back the acquired frame.
                let tex_desc = D3D11_TEXTURE2D_DESC {
                    Width: width,
                    Height: height,
                    MipLevels: 1,
                    ArraySize: 1,
                    Format: windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM,
                    SampleDesc: windows::Win32::Graphics::Dxgi::Common::DXGI_SAMPLE_DESC {
                        Count: 1,
                        Quality: 0,
                    },
                    Usage: D3D11_USAGE_STAGING,
                    BindFlags: 0,
                    CPUAccessFlags: (D3D11_CPU_ACCESS_READ.0 | D3D11_CPU_ACCESS_WRITE.0) as u32,
                    MiscFlags: 0,
                };
                let mut staging: Option<ID3D11Texture2D> = None;
                device
                    .CreateTexture2D(&tex_desc, None, Some(&mut staging))
                    .map_err(|e| Error::Internal(format!("CreateTexture2D: {e}")))?;
                let staging = staging.ok_or_else(|| Error::Internal("no staging texture".into()))?;

                self.dupl = Some(dupl);
                self.device = Some(device);
                self.context = Some(context);
                self.staging = Some(staging);
                self.width = Some(width);
                self.height = Some(height);
                Ok(())
            }
        }

        fn reset(&mut self) {
            self.dupl = None;
            self.staging = None;
            self.context = None;
            self.device = None;
            self.width = None;
            self.height = None;
        }
    }

    impl Default for DxgiCapturer {
        fn default() -> Self {
            Self::new()
        }
    }

    impl Capturer for DxgiCapturer {
        fn grab(&mut self, timeout_ms: u32) -> Result<BgraFrame> {
            self.ensure_init()?;
            unsafe {
                let dupl = self.dupl.as_ref().unwrap();
                let mut frame_info = DXGI_OUTDUPL_FRAME_INFO::default();
                let mut resource: Option<IDXGIResource> = None;
                let hr = dupl.AcquireNextFrame(timeout_ms, &mut frame_info, &mut resource);
                if let Err(e) = hr {
                    let code = e.code();
                    if code == DXGI_ERROR_WAIT_TIMEOUT {
                        return Err(Error::Internal("timeout".into()));
                    }
                    if code == DXGI_ERROR_ACCESS_LOST {
                        self.reset();
                        return Err(Error::Internal("access lost".into()));
                    }
                    return Err(Error::Internal(format!("AcquireNextFrame: {e:?}")));
                }
                // Pointer-only updates do not provide a new desktop image.
                if frame_info.LastPresentTime == 0 {
                    dupl.ReleaseFrame()
                        .map_err(|e| Error::Internal(format!("ReleaseFrame: {e}")))?;
                    return Err(Error::Internal("timeout".into()));
                }
                let copied = (|| -> Result<()> {
                    let resource = resource.ok_or_else(|| Error::Internal("no desktop resource".into()))?;
                    let tex: ID3D11Texture2D = resource
                        .cast()
                        .map_err(|e| Error::Internal(format!("cast texture: {e}")))?;
                    let context = self.context.as_ref().unwrap();
                    let staging = self.staging.as_ref().unwrap();
                    context.CopyResource(staging, &tex);
                    Ok(())
                })();
                let release = dupl.ReleaseFrame();
                copied?;
                release.map_err(|e| Error::Internal(format!("ReleaseFrame: {e}")))?;
                let context = self.context.as_ref().unwrap();
                let staging = self.staging.as_ref().unwrap();

                let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
                context
                    .Map(staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))
                    .map_err(|e| Error::Internal(format!("Map: {e}")))?;
                let (w, h) = (self.width.unwrap(), self.height.unwrap());
                let row_pitch = mapped.RowPitch as usize;
                let mut data = Vec::with_capacity((w * h * 4) as usize);
                let src = mapped.pData as *const u8;
                for y in 0..h as usize {
                    let row = std::slice::from_raw_parts(src.add(y * row_pitch), (w * 4) as usize);
                    data.extend_from_slice(row);
                }
                context.Unmap(staging, 0);
                BgraFrame::new(w, h, data)
            }
        }

        fn dimensions(&self) -> Option<(u32, u32)> {
            match (self.width, self.height) {
                (Some(w), Some(h)) => Some((w, h)),
                _ => None,
            }
        }
    }
}

#[cfg(windows)]
pub use dxgi::DxgiCapturer;

/// A synthetic capturer for non-Windows hosts and tests.
pub struct SyntheticCapturer {
    width: u32,
    height: u32,
    counter: u8,
}

impl SyntheticCapturer {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            counter: 0,
        }
    }
}

impl Capturer for SyntheticCapturer {
    fn grab(&mut self, _timeout_ms: u32) -> Result<BgraFrame> {
        self.counter = self.counter.wrapping_add(8);
        let mut data = Vec::with_capacity((self.width * self.height * 4) as usize);
        for _ in 0..(self.width * self.height) {
            data.extend_from_slice(&[self.counter, 0x60, 0x90, 0xff]);
        }
        BgraFrame::new(self.width, self.height, data)
    }
    fn dimensions(&self) -> Option<(u32, u32)> {
        Some((self.width, self.height))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn synthetic_capture_changes_frames() {
        let mut c = SyntheticCapturer::new(8, 8);
        let a = c.grab(0).unwrap();
        let b = c.grab(0).unwrap();
        assert_eq!(a.width, 8);
        assert_ne!(a.data, b.data);
        assert_eq!(c.dimensions(), Some((8, 8)));
    }
}

#[cfg(windows)]
#[test]
#[ignore = "requires an interactive desktop"]
fn desktop_dxgi() {
    let mut cap = DxgiCapturer::new();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    let f = loop {
        assert!(
            std::time::Instant::now() < deadline,
            "no visible desktop update within 5s"
        );
        match cap.grab(300) {
            Ok(frame)
                if frame
                    .data
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .any(|px| px[..3] != [0, 0, 0]) =>
            {
                break frame
            }
            Ok(_) => continue,
            Err(Error::Internal(msg)) if msg == "timeout" => continue,
            Err(e) => panic!("{e}"),
        }
    };
    assert_eq!(cap.dimensions(), Some((f.width, f.height)));
    assert!(f.width > 0 && f.height > 0);
    println!("Desktop {}x{}, {} bytes", f.width, f.height, f.data.len());
}
