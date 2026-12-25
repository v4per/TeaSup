//! Bounded `FileFrame` transport. Authentication and routing are caller responsibilities.
use prost::Message;
use teasup_common::{Error, Result};
use teasup_protocol::{pb::file_frame::Kind, FileFrame};
use tokio::io::{AsyncRead, AsyncWrite};

const MAX_FILE_FRAME: usize = teasup_common::limits::FILE_CHUNK + teasup_common::limits::CONTROL_MAX;

fn validate(frame: &FileFrame) -> Result<()> {
    match &frame.kind {
        Some(Kind::Chunk(chunk)) if chunk.data.len() > teasup_common::limits::FILE_CHUNK => {
            Err(Error::Protocol("file chunk too large".into()))
        }
        None => Err(Error::Protocol("empty file frame".into())),
        _ => Ok(()),
    }
}

pub async fn send<W: AsyncWrite + Unpin>(writer: &mut W, frame: &FileFrame) -> Result<()> {
    validate(frame)?;
    super::framing::write_frame(writer, &frame.encode_to_vec(), MAX_FILE_FRAME).await
}

pub async fn recv<R: AsyncRead + Unpin>(reader: &mut R) -> Result<FileFrame> {
    let bytes = super::framing::read_frame(reader, MAX_FILE_FRAME).await?;
    let frame = FileFrame::decode(bytes.as_slice()).map_err(|error| Error::Protocol(error.to_string()))?;
    validate(&frame)?;
    Ok(frame)
}
