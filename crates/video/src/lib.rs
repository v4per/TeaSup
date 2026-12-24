//! Video encoding/decoding abstraction.
//!
//! MVP codec is JPEG (pure Rust, no native deps) so the monitoring path works
//! without a C++ toolchain. H.264/HW (FFmpeg) is intended to plug in behind the
//! same `Encoder`/`Decoder` traits when FFmpeg is available.

mod ffmpeg;
pub use ffmpeg::FfmpegEncoder;
use teasup_common::{Error, Result};

/// A raw BGRA frame (width x height x 4 bytes).
#[derive(Debug, Clone)]
pub struct BgraFrame {
    pub width: u32,
    pub height: u32,
    pub data: Vec<u8>,
}

impl BgraFrame {
    pub fn thumbnail(self, max: u32) -> Result<Self> {
        if self.width < 2 || self.height < 2 || max < 2 {
            return Err(Error::InvalidInput("empty frame".into()));
        }
        let w = self.width.min(max) & !1;
        let h = ((u64::from(self.height) * u64::from(w) / u64::from(self.width)) as u32 & !1).max(2);
        if w == self.width && h == self.height {
            return Ok(self);
        }
        Self::new(w, h, downscale_bgra(&self.data, self.width, self.height, w, h))
    }

    pub fn new(width: u32, height: u32, data: Vec<u8>) -> Result<Self> {
        if data.len() != (width as usize * height as usize * 4) {
            return Err(Error::InvalidInput(format!(
                "BGRA size mismatch: {} != {}x{}x4",
                data.len(),
                width,
                height
            )));
        }
        Ok(Self { width, height, data })
    }
}

/// Video profile that influences size/quality.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Profile {
    /// Thumbnail grid: low fps, downscaled, low quality.
    Monitor,
    /// Full-size remote control stream.
    Control,
}

/// Encode a raw frame to a compressed packet.
pub trait Encoder {
    fn encode(&mut self, frame: &BgraFrame, profile: Profile) -> Result<Vec<u8>>;
}

/// Decode a compressed packet back to a raw frame.
pub trait Decoder {
    fn decode(&mut self, data: &[u8]) -> Result<BgraFrame>;
}

/// JPEG encoder with per-profile quality and optional downscaling.
pub struct JpegEncoder {
    quality: u8,
    max_width: u32,
}

impl JpegEncoder {
    pub fn new() -> Self {
        Self {
            quality: 75,
            max_width: 0,
        }
    }

    pub fn with_quality(mut self, q: u8) -> Self {
        self.quality = q.clamp(1, 100);
        self
    }

    pub fn with_max_width(mut self, w: u32) -> Self {
        self.max_width = w;
        self
    }
}

impl Default for JpegEncoder {
    fn default() -> Self {
        Self::new()
    }
}

impl Encoder for JpegEncoder {
    fn encode(&mut self, frame: &BgraFrame, profile: Profile) -> Result<Vec<u8>> {
        let (mut w, mut h) = (frame.width, frame.height);
        let mut bgra = frame.data.clone();
        if self.max_width > 0 && w > self.max_width {
            let scale = self.max_width as f32 / w as f32;
            let nw = (w as f32 * scale).round() as u32;
            let nh = (h as f32 * scale).round() as u32;
            bgra = downscale_bgra(&bgra, w, h, nw, nh);
            w = nw;
            h = nh;
        }
        let rgb = bgra_to_rgb(&bgra);
        let quality = match profile {
            Profile::Monitor => self.quality.min(60),
            Profile::Control => self.quality,
        };
        let mut out = Vec::new();
        let enc = jpeg_encoder::Encoder::new(&mut out, quality);
        enc.encode(&rgb, w as u16, h as u16, jpeg_encoder::ColorType::Rgb)
            .map_err(|e| Error::InvalidInput(format!("jpeg encode: {e}")))?;
        Ok(out)
    }
}

/// JPEG decoder producing a BGRA frame.
pub struct JpegDecoder;

impl Decoder for JpegDecoder {
    fn decode(&mut self, data: &[u8]) -> Result<BgraFrame> {
        let img = image::load_from_memory_with_format(data, image::ImageFormat::Jpeg)
            .map_err(|e| Error::InvalidInput(format!("jpeg decode: {e}")))?
            .to_rgba8();
        let (w, h) = (img.width(), img.height());
        let mut bgra = Vec::with_capacity((w * h * 4) as usize);
        for px in img.pixels() {
            let [r, g, b, a] = px.0;
            bgra.extend_from_slice(&[b, g, r, a]);
        }
        BgraFrame::new(w, h, bgra)
    }
}

fn bgra_to_rgb(bgra: &[u8]) -> Vec<u8> {
    let mut rgb = Vec::with_capacity(bgra.len() / 4 * 3);
    for c in bgra.as_chunks::<4>().0 {
        rgb.push(c[2]);
        rgb.push(c[1]);
        rgb.push(c[0]);
    }
    rgb
}

fn downscale_bgra(src: &[u8], sw: u32, sh: u32, dw: u32, dh: u32) -> Vec<u8> {
    let mut out = vec![0u8; (dw * dh * 4) as usize];
    for y in 0..dh {
        let sy = (y * sh) / dh;
        for x in 0..dw {
            let sx = (x * sw) / dw;
            let si = ((sy * sw + sx) * 4) as usize;
            let di = ((y * dw + x) * 4) as usize;
            out[di..di + 4].copy_from_slice(&src[si..si + 4]);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solid_frame(w: u32, h: u32, b: u8) -> BgraFrame {
        let mut data = Vec::with_capacity((w * h * 4) as usize);
        for _ in 0..(w * h) {
            data.extend_from_slice(&[b, 0x80, 0x80, 0xff]);
        }
        BgraFrame::new(w, h, data).unwrap()
    }

    #[test]
    fn jpeg_roundtrip_keeps_dimensions() {
        let frame = solid_frame(64, 48, 0x33);
        let mut enc = JpegEncoder::new();
        let bytes = enc.encode(&frame, Profile::Control).unwrap();
        let mut dec = JpegDecoder;
        let out = dec.decode(&bytes).unwrap();
        assert_eq!(out.width, 64);
        assert_eq!(out.height, 48);
        assert_eq!(out.data.len(), 64 * 48 * 4);
    }

    #[test]
    fn monitor_profile_downscales() {
        let frame = solid_frame(640, 480, 0x20);
        let mut enc = JpegEncoder::new().with_max_width(320);
        let bytes = enc.encode(&frame, Profile::Monitor).unwrap();
        let mut dec = JpegDecoder;
        let out = dec.decode(&bytes).unwrap();
        assert_eq!(out.width, 320);
        assert_eq!(out.height, 240);
    }

    #[test]
    fn bgra_size_is_validated() {
        assert!(BgraFrame::new(10, 10, vec![0; 5]).is_err());
    }
}
