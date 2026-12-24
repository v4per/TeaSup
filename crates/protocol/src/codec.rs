use teasup_common::limits::CONTROL_MAX;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

/// Encode a payload as `[u32 big-endian length][payload]`.
pub fn encode_frame(payload: &[u8]) -> Result<Vec<u8>, FrameError> {
    if payload.len() > CONTROL_MAX {
        return Err(FrameError::TooLarge {
            len: payload.len(),
            max: CONTROL_MAX,
        });
    }
    let mut out = Vec::with_capacity(4 + payload.len());
    out.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    out.extend_from_slice(payload);
    Ok(out)
}

/// Decode a single length-prefixed frame from a byte slice. Returns `(payload, remaining)`.
pub fn decode_frame(input: &[u8]) -> Result<(&[u8], &[u8]), FrameError> {
    if input.len() < 4 {
        return Err(FrameError::Truncated);
    }
    let len = u32::from_be_bytes([input[0], input[1], input[2], input[3]]) as usize;
    if len > CONTROL_MAX {
        return Err(FrameError::TooLarge {
            len,
            max: CONTROL_MAX,
        });
    }
    if input.len() < 4 + len {
        return Err(FrameError::Truncated);
    }
    Ok((&input[4..4 + len], &input[4 + len..]))
}

/// Read one length-prefixed frame from an async reader, enforcing `max`.
pub async fn read_frame<R: AsyncRead + Unpin>(reader: &mut R, max: usize) -> Result<Vec<u8>, FrameError> {
    let len = reader.read_u32().await? as usize;
    if len > max {
        return Err(FrameError::TooLarge { len, max });
    }
    let mut buf = vec![0u8; len];
    reader.read_exact(&mut buf).await?;
    Ok(buf)
}

/// Write one length-prefixed frame to an async writer.
pub async fn write_frame<W: AsyncWrite + Unpin>(
    writer: &mut W,
    payload: &[u8],
    max: usize,
) -> Result<(), FrameError> {
    if payload.len() > max {
        return Err(FrameError::TooLarge {
            len: payload.len(),
            max,
        });
    }
    writer.write_u32(payload.len() as u32).await?;
    writer.write_all(payload).await?;
    writer.flush().await?;
    Ok(())
}

#[derive(Debug, thiserror::Error)]
pub enum FrameError {
    #[error("frame too large: {len} > {max}")]
    TooLarge { len: usize, max: usize },
    #[error("truncated frame")]
    Truncated,
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

impl From<FrameError> for teasup_common::Error {
    fn from(e: FrameError) -> Self {
        teasup_common::Error::Protocol(e.to_string())
    }
}
