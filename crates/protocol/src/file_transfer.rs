//! Validation of a single incoming file stream; this module performs no filesystem I/O.
//! Lexical validation alone does not defend against reparse points or races.

use sha2::{Digest, Sha256};
use teasup_common::limits::FILE_CHUNK;

use crate::{FileBegin, FileChunk, FileEnd};

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum FileTransferError {
    #[error("invalid transfer ID")]
    TransferId,
    #[error("invalid relative path")]
    Path,
    #[error("file exceeds size limit")]
    Size,
    #[error("invalid file chunk or offset")]
    Chunk,
    #[error("file size does not match declaration")]
    Incomplete,
    #[error("SHA-256 mismatch or invalid digest")]
    Digest,
    #[error("transfer already failed")]
    Failed,
}

/// A lexical check only: callers must separately enforce trusted roots and
/// prevent reparse-point traversal and replacement when accessing Windows files.
pub fn validate_relative_path(path: &str) -> Result<(), FileTransferError> {
    if path.is_empty() || path.len() > 4096 || path.starts_with(['/', '\\']) {
        return Err(FileTransferError::Path);
    }
    for part in path.split(['/', '\\']) {
        if part.is_empty()
            || part == "."
            || part == ".."
            || part.ends_with(['.', ' '])
            || part.len() > 255
            || part
                .chars()
                .any(|c| c.is_control() || matches!(c, '<' | '>' | ':' | '"' | '|' | '?' | '*'))
        {
            return Err(FileTransferError::Path);
        }
        let stem = part
            .split('.')
            .next()
            .unwrap_or_default()
            .trim_end()
            .to_ascii_uppercase();
        if matches!(
            stem.as_str(),
            "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
        ) || ((stem.starts_with("COM") || stem.starts_with("LPT"))
            && matches!(
                &stem[3..],
                "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
            ))
        {
            return Err(FileTransferError::Path);
        }
    }
    Ok(())
}

/// Incrementally checks one file; pass only accepted bytes to a temporary file.
/// The caller must enforce aggregate quotas, protect the destination, and publish
/// the temporary file only after `finish` succeeds.
pub struct FileVerifier {
    expected: u64,
    received: u64,
    hash: Sha256,
    failed: bool,
}

impl FileVerifier {
    pub fn new(begin: &FileBegin, max_size: u64) -> Result<Self, FileTransferError> {
        if begin.transfer_id.is_empty()
            || begin.transfer_id.len() > 128
            || !begin
                .transfer_id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
        {
            return Err(FileTransferError::TransferId);
        }
        validate_relative_path(&begin.relative_path)?;
        if begin.size > max_size {
            return Err(FileTransferError::Size);
        }
        Ok(Self {
            expected: begin.size,
            received: 0,
            hash: Sha256::new(),
            failed: false,
        })
    }

    pub fn chunk(&mut self, chunk: &FileChunk) -> Result<(), FileTransferError> {
        if self.failed {
            return Err(FileTransferError::Failed);
        }
        let next = self.received.checked_add(chunk.data.len() as u64);
        if chunk.data.is_empty()
            || chunk.data.len() > FILE_CHUNK
            || chunk.offset != self.received
            || next.is_none_or(|n| n > self.expected)
        {
            self.failed = true;
            return Err(FileTransferError::Chunk);
        }
        self.hash.update(&chunk.data);
        self.received = next.expect("checked above");
        Ok(())
    }

    pub fn finish(self, end: &FileEnd) -> Result<(), FileTransferError> {
        if self.failed {
            return Err(FileTransferError::Failed);
        }
        if self.received != self.expected {
            return Err(FileTransferError::Incomplete);
        }
        let digest = format!("{:x}", self.hash.finalize());
        if end.sha256.len() != 64 || !end.sha256.eq_ignore_ascii_case(&digest) {
            return Err(FileTransferError::Digest);
        }
        Ok(())
    }
}
