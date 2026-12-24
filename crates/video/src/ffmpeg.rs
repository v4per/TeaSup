use super::{BgraFrame, Encoder, Profile};
use std::{
    io::{Read, Write},
    path::PathBuf,
    process::{Command, Stdio},
    time::{Duration, Instant},
};
use teasup_common::{limits::MEDIA_MAX, Error, Result};

/// One independent Annex B access unit per thumbnail. No inter-frame dependencies.
pub struct FfmpegEncoder {
    path: PathBuf,
    selected: Option<&'static str>,
}
impl FfmpegEncoder {
    pub fn from_env() -> Option<Self> {
        let path = PathBuf::from(std::env::var_os("TEASUP_FFMPEG")?);
        (path.is_absolute() && path.is_file()).then_some(Self { path, selected: None })
    }

    fn packet(&self, f: &BgraFrame, codec: &str) -> Result<Vec<u8>> {
        let mut cmd = Command::new(&self.path);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x08000000);
        }
        let mut child = cmd
            .args([
                "-nostdin",
                "-loglevel",
                "error",
                "-f",
                "rawvideo",
                "-pix_fmt",
                "bgra",
                "-s",
                &format!("{}x{}", f.width, f.height),
                "-i",
                "pipe:0",
                "-frames:v",
                "1",
                "-c:v",
                codec,
                "-pix_fmt",
                "nv12",
                "-g",
                "1",
                "-f",
                "h264",
                "pipe:1",
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let mut input = child.stdin.take().unwrap();
        let output = child.stdout.take().unwrap();
        let mut bytes = Vec::new();
        std::thread::scope(|scope| -> Result<()> {
            let writer = scope.spawn(move || input.write_all(&f.data));
            let reader = scope.spawn(|| output.take(MEDIA_MAX as u64 + 1).read_to_end(&mut bytes));
            let start = Instant::now();
            let status = loop {
                match child.try_wait() {
                    Ok(Some(s)) => break s,
                    Ok(None) if start.elapsed() < Duration::from_secs(3) => {
                        std::thread::sleep(Duration::from_millis(10))
                    }
                    _ => {
                        let _ = child.kill();
                        let _ = child.wait();
                        return Err(Error::Internal("FFmpeg timeout".into()));
                    }
                }
            };
            writer.join().unwrap()?;
            reader.join().unwrap()?;
            if !status.success() {
                return Err(Error::Internal(format!("FFmpeg {codec}: {status}")));
            }
            Ok(())
        })?;
        if bytes.len() > MEDIA_MAX - 128
            || !(bytes.starts_with(&[0, 0, 1]) || bytes.starts_with(&[0, 0, 0, 1]))
        {
            return Err(Error::InvalidInput("invalid Annex B packet".into()));
        }
        Ok(bytes)
    }
}
impl Encoder for FfmpegEncoder {
    fn encode(&mut self, f: &BgraFrame, _: Profile) -> Result<Vec<u8>> {
        if let Some(codec) = self.selected {
            return self.packet(f, codec);
        }
        for codec in ["h264_nvenc", "h264_qsv", "h264_amf", "libx264", "libopenh264"] {
            if let Ok(bytes) = self.packet(f, codec) {
                self.selected = Some(codec);
                return Ok(bytes);
            }
        }
        Err(Error::Internal("no usable FFmpeg H.264 encoder".into()))
    }
}

#[test]
#[ignore = "requires TEASUP_FFMPEG"]
fn ffmpeg_probe() {
    let mut enc = FfmpegEncoder::from_env().unwrap();
    let f = BgraFrame::new(320, 180, vec![120; 320 * 180 * 4]).unwrap();
    let bytes = enc.encode(&f, Profile::Monitor).unwrap();
    println!("{:?}: {} bytes", enc.selected, bytes.len());
    for kind in [7, 8, 5] {
        assert!(bytes.windows(4).any(|w| w[..3] == [0, 0, 1] && w[3] & 31 == kind));
    }
}
