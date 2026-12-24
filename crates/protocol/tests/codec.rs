use teasup_common::limits::CONTROL_MAX;
use teasup_protocol::{action, decode_frame, encode_frame, module, request, Envelope, FrameError};

#[test]
fn frame_roundtrip() {
    let payload = b"hello tea";
    let enc = encode_frame(payload).unwrap();
    let (dec, rest) = decode_frame(&enc).unwrap();
    assert_eq!(dec, payload);
    assert!(rest.is_empty());
}

#[test]
fn frame_rejects_oversized() {
    let big = vec![0u8; CONTROL_MAX + 1];
    assert!(matches!(encode_frame(&big), Err(FrameError::TooLarge { .. })));
}

#[test]
fn frame_truncated() {
    assert!(matches!(decode_frame(&[1, 2, 3]), Err(FrameError::Truncated)));
    assert!(matches!(decode_frame(&[]), Err(FrameError::Truncated)));
    // declares 10 bytes, provides 2
    let mut buf = 10u32.to_be_bytes().to_vec();
    buf.extend_from_slice(&[0, 0]);
    assert!(matches!(decode_frame(&buf), Err(FrameError::Truncated)));
}

#[test]
fn envelope_roundtrip() {
    let env = request(module::SYSTEM, action::PING, b"ping".to_vec());
    let bytes = prost::Message::encode_to_vec(&env);
    let back = <Envelope as prost::Message>::decode(bytes.as_slice()).unwrap();
    assert_eq!(back.protocol_version, teasup_common::limits::PROTOCOL_VERSION);
    assert_eq!(back.module, "system");
    assert_eq!(back.action, "ping");
    assert_eq!(back.request_id, env.request_id);
    assert!(back.body.is_some());
}
