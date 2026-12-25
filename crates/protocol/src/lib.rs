//! TeaSup wire protocol: protobuf messages, framing codec and module/action constants.

pub mod codec;
pub mod constants;
pub mod file_transfer;

/// Generated prost types for `teasup.v1`.
pub mod pb {
    include!(concat!(env!("OUT_DIR"), "/teasup.v1.rs"));
}

pub use codec::{decode_frame, encode_frame, read_frame, write_frame, FrameError};
pub use constants::{action, module, Action, Module, ProtocolError};
pub use pb::{
    ClassroomHelp, ClassroomName, ClassroomStatus, Envelope, Event, FileBegin, FileChunk, FileEnd, FileFrame,
    InputEvent, IpcFrame, MediaFrame, NetworkApp, NetworkAppRules, NetworkBlockInternet, NetworkDomain,
    NetworkDomainFilter, NetworkFilterMode, NetworkStatus, Request, Response, TerminalData, TerminalExec,
    TerminalExecResult, TerminalFrame, TerminalOpen, TerminalResize, TrafficApp, TrafficHistory,
    TrafficReport, TrafficSite, TrafficWatch,
};

/// Input lock modes (`input.lock` payload): plain hook lock vs. black overlay.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LockMode {
    Transparent,
    Opaque,
}

impl LockMode {
    pub fn parse(bytes: &[u8]) -> Option<Self> {
        match bytes.trim_ascii() {
            b"TRANSPARENT" => Some(Self::Transparent),
            b"OPAQUE" => Some(Self::Opaque),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Transparent => "TRANSPARENT",
            Self::Opaque => "OPAQUE",
        }
    }
}

/// Build a request envelope.
pub fn request(module: &str, action: &str, payload: Vec<u8>) -> Envelope {
    Envelope {
        protocol_version: teasup_common::limits::PROTOCOL_VERSION,
        request_id: teasup_common::RequestId::new().to_string(),
        module: module.to_string(),
        action: action.to_string(),
        body: Some(pb::envelope::Body::Request(Request { payload })),
        meta: Default::default(),
    }
}

/// Build a response envelope correlated with `request_id`.
pub fn response(request_id: &str, code: i32, message: &str, payload: Vec<u8>) -> Envelope {
    Envelope {
        protocol_version: teasup_common::limits::PROTOCOL_VERSION,
        request_id: request_id.to_string(),
        module: String::new(),
        action: String::new(),
        body: Some(pb::envelope::Body::Response(Response {
            code,
            message: message.to_string(),
            payload,
        })),
        meta: Default::default(),
    }
}

/// Build an event envelope.
pub fn event(module: &str, action: &str, seq: u64, payload: Vec<u8>) -> Envelope {
    Envelope {
        protocol_version: teasup_common::limits::PROTOCOL_VERSION,
        request_id: String::new(),
        module: module.to_string(),
        action: action.to_string(),
        body: Some(pb::envelope::Body::Event(Event { seq, payload })),
        meta: Default::default(),
    }
}
