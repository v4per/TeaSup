//! File-stream relay primitive; not registered as a remote service route.
use prost::Message;
use teasup_common::{Error, Result};
use teasup_protocol::{
    file_transfer::FileVerifier,
    pb::{envelope, file_frame::Kind, ipc_frame::Body},
    IpcFrame,
};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::time::{timeout, Duration};

const MAX_FILE_BYTES: u64 = 256 * 1024 * 1024;
const FRAME_TIMEOUT: Duration = Duration::from_secs(30);
static FILE_SLOT: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(1);

pub async fn serve(
    env: teasup_protocol::Envelope,
    master: &str,
    host: &crate::Host,
    session: Option<u32>,
    send: &mut quinn::SendStream,
    recv: &mut quinn::RecvStream,
) {
    let response = |code, message: &str| {
        let mut reply = teasup_protocol::response(&env.request_id, code, message, vec![]);
        reply.module = env.module.clone();
        reply.action = env.action.clone();
        reply
    };
    let Ok(_permit) = FILE_SLOT.try_acquire() else {
        host.audit.record(master, "files.distribute", "busy");
        crate::send_reply(send, &response(-1, "file transfer busy")).await;
        return;
    };
    let Some(sid) = session.or_else(|| crate::session::active_sessions().into_iter().next()) else {
        host.audit.record(master, "files.distribute", "no active session");
        crate::send_reply(send, &response(-1, "no active session")).await;
        return;
    };
    host.audit.record(master, "files.distribute", "started");
    let helper = crate::session::start_user_helper(sid).await;
    let Ok((_worker, mut pipe)) = helper else {
        host.audit
            .record(master, "files.distribute", "user helper unavailable");
        crate::send_reply(send, &response(-1, "user helper unavailable")).await;
        return;
    };
    if teasup_transport::framing::write_frame(
        send,
        &response(0, "ready").encode_to_vec(),
        teasup_common::limits::CONTROL_MAX,
    )
    .await
    .is_err()
    {
        return;
    }
    let result = tokio::time::timeout(Duration::from_secs(600), relay(recv, send, &mut pipe)).await;
    let detail = match result {
        Ok(Ok(())) => "completed",
        _ => "failed",
    };
    host.audit.record(master, "files.distribute", detail);
    let _ = send.finish();
}

/// Relay one framed stream to an already authenticated user helper. Both sides
/// validate the stream. Callers must authorize the master and limit concurrency.
pub async fn relay<R, W, P>(source: &mut R, replies: &mut W, helper: &mut P) -> Result<()>
where
    R: AsyncRead + Unpin,
    W: AsyncWrite + Unpin,
    P: AsyncRead + AsyncWrite + Unpin,
{
    let mut verifier: Option<FileVerifier> = None;
    let mut seq = 0u64;
    loop {
        let frame = timeout(FRAME_TIMEOUT, teasup_transport::file_transfer::recv(source))
            .await
            .map_err(|_| Error::Protocol("file frame timeout".into()))??;
        let done = matches!(frame.kind, Some(Kind::End(_)));
        match &frame.kind {
            Some(Kind::Begin(begin)) if verifier.is_none() => {
                verifier = Some(
                    FileVerifier::new(begin, MAX_FILE_BYTES).map_err(|e| Error::Protocol(e.to_string()))?,
                );
            }
            Some(Kind::Chunk(chunk)) => verifier
                .as_mut()
                .ok_or_else(|| Error::Protocol("missing file begin".into()))?
                .chunk(chunk)
                .map_err(|e| Error::Protocol(e.to_string()))?,
            Some(Kind::End(end)) => verifier
                .take()
                .ok_or_else(|| Error::Protocol("missing file begin".into()))?
                .finish(end)
                .map_err(|e| Error::Protocol(e.to_string()))?,
            _ => return Err(Error::Protocol("unexpected file frame".into())),
        }
        seq = seq
            .checked_add(1)
            .ok_or_else(|| Error::Protocol("file sequence overflow".into()))?;
        let request = IpcFrame {
            seq,
            body: Some(Body::File(frame)),
        };
        timeout(FRAME_TIMEOUT, teasup_ipc::send_frame(helper, &request))
            .await
            .map_err(|_| Error::Ipc("helper write timeout".into()))??;
        let reply = timeout(FRAME_TIMEOUT, teasup_ipc::recv_frame(helper))
            .await
            .map_err(|_| Error::Ipc("helper response timeout".into()))??;
        let Some(Body::Envelope(response)) = reply.body else {
            return Err(Error::Ipc("invalid helper response".into()));
        };
        if reply.seq != seq || response.request_id != seq.to_string() {
            return Err(Error::Ipc("helper response sequence mismatch".into()));
        }
        let ok = matches!(&response.body, Some(envelope::Body::Response(r)) if r.code == 0);
        if !matches!(&response.body, Some(envelope::Body::Response(_))) {
            return Err(Error::Ipc("invalid helper response body".into()));
        }
        timeout(
            FRAME_TIMEOUT,
            teasup_transport::framing::write_frame(
                replies,
                &response.encode_to_vec(),
                teasup_common::limits::CONTROL_MAX,
            ),
        )
        .await
        .map_err(|_| Error::Protocol("file acknowledgement timeout".into()))??;
        if !ok {
            return Err(Error::Ipc("user helper refused file".into()));
        }
        if done {
            return Ok(());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use teasup_protocol::{FileBegin, FileChunk, FileEnd, FileFrame};

    #[tokio::test]
    async fn relay_checks_order_and_forwards_acknowledged_frames() {
        let (mut client_write, mut source) = tokio::io::duplex(8192);
        let (mut replies, mut client_read) = tokio::io::duplex(8192);
        let (mut pipe, mut mock) = tokio::io::duplex(8192);
        let server = tokio::spawn(async move { relay(&mut source, &mut replies, &mut pipe).await });
        let worker = tokio::spawn(async move {
            for expected in 1..=3 {
                let frame = teasup_ipc::recv_file(&mut mock).await.unwrap();
                assert_eq!(frame.seq, expected);
                let env = teasup_protocol::response(&expected.to_string(), 0, "ok", vec![]);
                teasup_ipc::send_frame(
                    &mut mock,
                    &IpcFrame {
                        seq: expected,
                        body: Some(Body::Envelope(env)),
                    },
                )
                .await
                .unwrap();
            }
        });
        let frames = [
            Kind::Begin(FileBegin {
                transfer_id: "one".into(),
                relative_path: "file.txt".into(),
                size: 3,
            }),
            Kind::Chunk(FileChunk {
                offset: 0,
                data: b"abc".to_vec(),
            }),
            Kind::End(FileEnd {
                sha256: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad".into(),
            }),
        ];
        for kind in frames {
            teasup_transport::file_transfer::send(&mut client_write, &FileFrame { kind: Some(kind) })
                .await
                .unwrap();
            let reply =
                teasup_transport::framing::read_frame(&mut client_read, teasup_common::limits::CONTROL_MAX)
                    .await
                    .unwrap();
            assert!(
                matches!(teasup_protocol::Envelope::decode(reply.as_slice()).unwrap().body, Some(envelope::Body::Response(r)) if r.code == 0)
            );
        }
        worker.await.unwrap();
        server.await.unwrap().unwrap();
    }

    #[tokio::test]
    async fn relay_refuses_incorrect_digest_before_forwarding_end() {
        let (mut client_write, mut source) = tokio::io::duplex(8192);
        let (mut replies, mut client_read) = tokio::io::duplex(8192);
        let (mut pipe, mut mock) = tokio::io::duplex(8192);
        let server = tokio::spawn(async move { relay(&mut source, &mut replies, &mut pipe).await });
        let worker = tokio::spawn(async move {
            for expected in 1..=2 {
                let frame = teasup_ipc::recv_file(&mut mock).await.unwrap();
                assert_eq!(frame.seq, expected);
                let env = teasup_protocol::response(&expected.to_string(), 0, "ok", vec![]);
                teasup_ipc::send_frame(
                    &mut mock,
                    &IpcFrame {
                        seq: expected,
                        body: Some(Body::Envelope(env)),
                    },
                )
                .await
                .unwrap();
            }
            assert!(teasup_ipc::recv_file(&mut mock).await.is_err());
        });
        for kind in [
            Kind::Begin(FileBegin {
                transfer_id: "one".into(),
                relative_path: "file.txt".into(),
                size: 3,
            }),
            Kind::Chunk(FileChunk {
                offset: 0,
                data: b"abc".to_vec(),
            }),
        ] {
            teasup_transport::file_transfer::send(&mut client_write, &FileFrame { kind: Some(kind) })
                .await
                .unwrap();
            teasup_transport::framing::read_frame(&mut client_read, teasup_common::limits::CONTROL_MAX)
                .await
                .unwrap();
        }
        teasup_transport::file_transfer::send(
            &mut client_write,
            &FileFrame {
                kind: Some(Kind::End(FileEnd {
                    sha256: "0".repeat(64),
                })),
            },
        )
        .await
        .unwrap();
        assert!(server.await.unwrap().is_err());
        worker.await.unwrap();
    }
}
