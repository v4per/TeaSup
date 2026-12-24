use teasup_ipc::{decode_ipc, encode_ipc, pipe_name, recv_frame, send_frame, SharedRing};
use teasup_protocol::{request, IpcFrame};

#[test]
fn ipc_frame_codec_roundtrip() {
    let env = request("system", "ping", b"hi".to_vec());
    let ipc = IpcFrame {
        seq: 7,
        body: Some(teasup_protocol::pb::ipc_frame::Body::Envelope(env)),
    };
    let bytes = encode_ipc(&ipc).unwrap();
    let back = decode_ipc(&bytes).unwrap();
    assert_eq!(back.seq, 7);
    assert!(matches!(
        back.body,
        Some(teasup_protocol::pb::ipc_frame::Body::Envelope(_))
    ));
}

#[test]
fn pipe_name_is_session_scoped() {
    assert_eq!(pipe_name(3, "abc"), r"\\.\pipe\teasup-worker-3-abc");
    assert_ne!(pipe_name(1, "x"), pipe_name(2, "x"));
}

#[test]
fn shared_ring_roundtrip() {
    let name = format!("Local\\teasup-test-ring-{}", std::process::id());
    let size = 1 << 20;
    let ring = SharedRing::open(&name, size, true).unwrap();
    assert!(ring.capacity() >= size);
    let data = vec![0xABu8; 100_000];
    ring.write(&data).unwrap();
    let got = ring.read(data.len()).unwrap();
    assert_eq!(got, data);
}

#[tokio::test]
async fn strict_pipe_acl_allows_owner_and_reports_client_pid() {
    let name = format!(r"\\.\pipe\teasup-test-acl-{}-1", std::process::id());
    let server = teasup_ipc::pipe::create_server(&name).unwrap();
    let name_clone = name.clone();
    let client_task = tokio::spawn(async move {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
        loop {
            match tokio::net::windows::named_pipe::ClientOptions::new().open(&name_clone) {
                Ok(c) => {
                    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
                    drop(c);
                    break;
                }
                Err(_) if std::time::Instant::now() < deadline => {
                    tokio::time::sleep(std::time::Duration::from_millis(20)).await;
                }
                Err(e) => panic!("client open failed: {e}"),
            }
        }
    });
    tokio::time::timeout(std::time::Duration::from_secs(2), server.connect())
        .await
        .expect("accept timeout")
        .unwrap();
    let pid = teasup_ipc::pipe::client_pid(&server).unwrap();
    assert_eq!(pid, std::process::id());
    client_task.await.unwrap();
}

#[tokio::test]
async fn ipc_pipe_roundtrip() {
    use tokio::net::windows::named_pipe::ServerOptions;
    let name = format!(r"\\.\pipe\teasup-test-{}-{}", std::process::id(), 12345);
    let server = ServerOptions::new()
        .first_pipe_instance(true)
        .create(&name)
        .unwrap();
    let name_clone = name.clone();
    let client_task = tokio::spawn(async move {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
        loop {
            match tokio::net::windows::named_pipe::ClientOptions::new().open(&name_clone) {
                Ok(mut c) => {
                    send_frame(&mut c, &IpcFrame { seq: 1, body: None })
                        .await
                        .unwrap();
                    let echo = recv_frame(&mut c).await.unwrap();
                    assert_eq!(echo.seq, 2);
                    break;
                }
                Err(_) if std::time::Instant::now() < deadline => {
                    tokio::time::sleep(std::time::Duration::from_millis(20)).await;
                }
                Err(e) => panic!("client open failed: {e}"),
            }
        }
    });
    server.connect().await.unwrap();
    let mut srv = server;
    let got = recv_frame(&mut srv).await.unwrap();
    assert_eq!(got.seq, 1);
    send_frame(&mut srv, &IpcFrame { seq: 2, body: None })
        .await
        .unwrap();
    client_task.await.unwrap();
}
