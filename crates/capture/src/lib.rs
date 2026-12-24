//! Screen capture, primarily via the DXGI Desktop Duplication API.
//!
//! `DxgiCapturer` lazily initializes the duplication (so it can be created on a
//! host without an interactive desktop without failing); construction of the
//! session itself happens on the first `grab()` call.

use teasup_common::{Error, Result};
use teasup_video::BgraFrame;

/// A desktop output available for capture. `index` matches the monitor
/// argument of [`DxgiCapturer::with_monitor`] and the capture start payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonitorInfo {
    pub index: u32,
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub x: i32,
    pub y: i32,
    pub primary: bool,
}

/// Enumerate attached desktop outputs in DXGI order (index 0 is the first).
pub fn monitors() -> Vec<MonitorInfo> {
    #[cfg(windows)]
    {
        dxgi::monitors()
    }
    #[cfg(not(windows))]
    {
        Vec::new()
    }
}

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
        CreateDXGIFactory1, IDXGIAdapter, IDXGIFactory1, IDXGIOutput1, IDXGIOutputDuplication, IDXGIResource,
        DXGI_ERROR_ACCESS_LOST, DXGI_ERROR_WAIT_TIMEOUT, DXGI_OUTDUPL_FRAME_INFO,
    };
    use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MONITORINFOEXW};

    fn outputs() -> Result<Vec<(IDXGIAdapter, IDXGIOutput1)>> {
        unsafe {
            let factory: IDXGIFactory1 =
                CreateDXGIFactory1().map_err(|e| Error::Internal(format!("CreateDXGIFactory1: {e}")))?;
            let mut found = Vec::new();
            let mut a = 0;
            while let Ok(adapter1) = factory.EnumAdapters1(a) {
                a += 1;
                let adapter: IDXGIAdapter = adapter1
                    .cast()
                    .map_err(|e| Error::Internal(format!("adapter cast: {e}")))?;
                let mut o = 0;
                while let Ok(output) = adapter.EnumOutputs(o) {
                    o += 1;
                    let Ok(output1) = output.cast::<IDXGIOutput1>() else {
                        continue;
                    };
                    if let Ok(desc) = output1.GetDesc() {
                        if desc.AttachedToDesktop.as_bool() {
                            found.push((adapter.clone(), output1));
                        }
                    }
                }
            }
            Ok(found)
        }
    }

    pub fn monitors() -> Vec<MonitorInfo> {
        let Ok(found) = outputs() else {
            return Vec::new();
        };
        found
            .iter()
            .enumerate()
            .filter_map(|(i, (_, output))| {
                // SAFETY: `output` is a live DXGI output for the duration of the loop.
                let desc = unsafe { output.GetDesc() }.ok()?;
                let r = desc.DesktopCoordinates;
                let mut mi = MONITORINFOEXW::default();
                mi.monitorInfo.cbSize = std::mem::size_of::<MONITORINFOEXW>() as u32;
                // MONITORINFOF_PRIMARY is 1 (windows crate does not export the constant).
                let primary = unsafe { GetMonitorInfoW(desc.Monitor, &mut mi.monitorInfo) }.as_bool()
                    && (mi.monitorInfo.dwFlags & 1) != 0;
                Some(MonitorInfo {
                    index: i as u32,
                    name: String::from_utf16_lossy(&desc.DeviceName)
                        .trim_end_matches('\0')
                        .to_string(),
                    width: (r.right - r.left).max(0) as u32,
                    height: (r.bottom - r.top).max(0) as u32,
                    x: r.left,
                    y: r.top,
                    primary,
                })
            })
            .collect()
    }

    pub struct DxgiCapturer {
        monitor: u32,
        dupl: Option<IDXGIOutputDuplication>,
        device: Option<ID3D11Device>,
        context: Option<ID3D11DeviceContext>,
        staging: Option<ID3D11Texture2D>,
        width: Option<u32>,
        height: Option<u32>,
    }

    impl DxgiCapturer {
        pub fn new() -> Self {
            Self::with_monitor(0)
        }

        pub fn with_monitor(monitor: u32) -> Self {
            Self {
                monitor,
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
                let found = outputs()?;
                let count = found.len();
                let (adapter, output1) = found.into_iter().nth(self.monitor as usize).ok_or_else(|| {
                    Error::InvalidInput(format!("monitor {} not found ({count} available)", self.monitor))
                })?;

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

#[cfg(windows)]
#[test]
#[ignore = "requires an interactive desktop with attached monitors"]
fn every_monitor_is_capturable() {
    let list = monitors();
    assert!(!list.is_empty(), "no attached outputs");
    for m in &list {
        let mut cap = DxgiCapturer::with_monitor(m.index);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        let frame = loop {
            assert!(
                std::time::Instant::now() < deadline,
                "monitor {} gave no frame",
                m.index
            );
            match cap.grab(300) {
                Ok(f) => break f,
                Err(Error::Internal(msg)) if msg == "timeout" => continue,
                Err(e) => panic!("monitor {}: {e}", m.index),
            }
        };
        assert!(frame.width > 0 && frame.height > 0);
        println!("Monitor {} {}: {}x{}", m.index, m.name, frame.width, frame.height);
    }
    assert!(DxgiCapturer::with_monitor(list.len() as u32).grab(0).is_err());
}

#[test]
fn monitor_list_is_consistent() {
    let list = monitors();
    for (i, m) in list.iter().enumerate() {
        assert_eq!(m.index, i as u32);
        assert!(m.width > 0 && m.height > 0, "{m:?}");
        assert!(!m.name.is_empty(), "{m:?}");
    }
    assert!(list.iter().filter(|m| m.primary).count() <= 1);
}
