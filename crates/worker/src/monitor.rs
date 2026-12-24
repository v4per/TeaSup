use std::time::{Duration, Instant};
use teasup_capture::{Capturer, DxgiCapturer};
use teasup_common::{Error, Result};
use teasup_protocol::{pb::ipc_frame::Body, IpcFrame, MediaFrame};
use teasup_video::{Encoder, JpegEncoder, Profile};
use tokio::sync::{mpsc::Sender, oneshot};

pub struct Options {
    id: String,
    width: u32,
    fps: u32,
    monitor: u32,
}
impl Options {
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        let bad = || super::invalid("expected id|MONITOR|width(64..960)|fps(1..5)[|monitor]");
        let text = std::str::from_utf8(bytes).map_err(|_| bad())?;
        let mut parts = text.split('|');
        let id = parts.next().ok_or_else(bad)?;
        if id.is_empty()
            || id.len() > 64
            || !id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b))
            || parts.next() != Some("MONITOR")
        {
            return Err(bad());
        }
        let width = parts
            .next()
            .and_then(|v| v.parse().ok())
            .filter(|v| (64..=960).contains(v))
            .ok_or_else(bad)?;
        let fps = parts
            .next()
            .and_then(|v| v.parse().ok())
            .filter(|v| (1..=5).contains(v))
            .ok_or_else(bad)?;
        let monitor = match parts.next() {
            None => 0,
            Some(v) => v.parse().ok().ok_or_else(bad)?,
        };
        if parts.next().is_some() {
            return Err(bad());
        }
        Ok(Self {
            id: id.into(),
            width,
            fps,
            monitor,
        })
    }
}

pub fn spawn(opts: Options, tx: Sender<IpcFrame>) -> oneshot::Receiver<()> {
    let (stop, cancel) = oneshot::channel();
    tokio::task::spawn_blocking(move || {
        let cap = DxgiCapturer::with_monitor(opts.monitor);
        if let Err(e) = pump(cap, opts, &tx, stop) {
            eprintln!("capture: {e}");
            let _ = tx.blocking_send(IpcFrame::default());
        }
    });
    cancel
}

fn pump(
    mut cap: impl Capturer,
    opts: Options,
    tx: &Sender<IpcFrame>,
    stop: oneshot::Sender<()>,
) -> Result<()> {
    let mut jpeg = JpegEncoder::new();
    let mut avc = teasup_video::FfmpegEncoder::from_env();
    let interval = Duration::from_secs(1) / opts.fps;
    let origin = Instant::now();
    let mut seq = 2;
    while !stop.is_closed() && !tx.is_closed() {
        let now = Instant::now();
        let raw = match cap.grab(200) {
            Ok(f) => f,
            Err(Error::Internal(s)) if s == "timeout" || s == "access lost" => continue,
            Err(e) => return Err(e),
        };
        let frame = raw.thumbnail(opts.width)?;
        let data = match avc.as_mut().map(|enc| enc.encode(&frame, Profile::Monitor)) {
            Some(Ok(packet)) => packet,
            other => {
                if let Some(Err(e)) = other {
                    eprintln!("H.264 unavailable: {e}, using JPEG");
                    avc = None;
                }
                jpeg.encode(&frame, Profile::Monitor)?
            }
        };
        seq += 1;
        let media = MediaFrame {
            stream_id: opts.id.clone(),
            data,
            keyframe: true,
            pts_us: origin.elapsed().as_micros() as i64,
            width: frame.width,
            height: frame.height,
        };
        if !stop.is_closed() {
            let _ = tx.try_send(IpcFrame {
                seq,
                body: Some(Body::Media(media)),
            });
        }
        std::thread::sleep(interval.saturating_sub(now.elapsed()));
    }
    Ok(())
}

#[test]
fn parses_optional_monitor() {
    let o = Options::parse(b"preview|MONITOR|480|3").unwrap();
    assert_eq!((o.width, o.fps, o.monitor), (480, 3, 0));
    let o = Options::parse(b"preview|MONITOR|480|3|2").unwrap();
    assert_eq!(o.monitor, 2);
    for s in [
        "preview|MONITOR|480|3|",
        "preview|MONITOR|480|3|x",
        "preview|MONITOR|480|3|1|2",
    ] {
        assert!(Options::parse(s.as_bytes()).is_err(), "{s}");
    }
}

#[test]
fn rejects_bad_limits() {
    for s in [
        "",
        "a|MONITOR|0|1",
        "a|MONITOR|320|0",
        "a|MONITOR|961|4",
        "a|MONITOR|320|6",
        "a|CONTROL|320|3",
    ] {
        assert!(Options::parse(s.as_bytes()).is_err());
    }
}
