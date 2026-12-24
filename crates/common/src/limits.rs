//! Frame and payload limits shared by protocol, IPC and transport.

pub const PROTOCOL_VERSION: u32 = 1;

/// Maximum control-frame payload (Envelope).
pub const CONTROL_MAX: usize = 256 * 1024;
/// Maximum media-frame payload.
pub const MEDIA_MAX: usize = 4 * 1024 * 1024;
/// Maximum single file chunk.
pub const FILE_CHUNK: usize = 4 * 1024 * 1024;
/// Maximum clipboard payload.
pub const CLIPBOARD_MAX: usize = 10 * 1024 * 1024;
/// Maximum concurrent streams per connection.
pub const MAX_STREAMS: u32 = 256;
