use std::net::SocketAddr;
use teasup_common::limits::CONTROL_MAX;
use teasup_crypto::Identity;
use teasup_transport::{client_endpoint, echo_client, echo_server_stream, server_endpoint, tls_identity};

#[tokio::test]
async fn file_frames_roundtrip_over_pinned_quic() {
    use teasup_protocol::{pb::file_frame::Kind, FileChunk, FileFrame};
    let server_tls = tls_identity(&Identity::generate()).unwrap();
    let client_tls = tls_identity(&Identity::generate()).unwrap();
    let server = server_endpoint("127.0.0.1:0".parse().unwrap(), &server_tls, &client_tls.cert_der).unwrap();
    let addr = server.local_addr().unwrap();
    let task = tokio::spawn(async move {
        let conn = server.accept().await.unwrap().await.unwrap();
        let (mut send, mut recv) = conn.accept_bi().await.unwrap();
        let frame = teasup_transport::file_transfer::recv(&mut recv).await.unwrap();
        teasup_transport::file_transfer::send(&mut send, &frame)
            .await
            .unwrap();
        send.finish().unwrap();
        let _ = send.stopped().await;
    });
    let client = client_endpoint(&client_tls, &server_tls.cert_der).unwrap();
    let conn = teasup_transport::connect(&client, addr).await.unwrap();
    let (mut send, mut recv) = conn.open_bi().await.unwrap();
    let frame = FileFrame {
        kind: Some(Kind::Chunk(FileChunk {
            offset: 0,
            data: vec![5; 300_000],
        })),
    };
    teasup_transport::file_transfer::send(&mut send, &frame)
        .await
        .unwrap();
    send.finish().unwrap();
    let received = teasup_transport::file_transfer::recv(&mut recv).await.unwrap();
    assert_eq!(received, frame);
    task.await.unwrap();
}

#[tokio::test]
async fn quic_pinned_handshake_and_echo() {
    let server_id = Identity::generate();
    let client_id = Identity::generate();
    let server_tls = tls_identity(&server_id).unwrap();
    let client_tls = tls_identity(&client_id).unwrap();

    let addr: SocketAddr = "127.0.0.1:0".parse().unwrap();
    let server = server_endpoint(addr, &server_tls, &client_tls.cert_der).unwrap();
    let bound = server.local_addr().unwrap();

    let server_task = tokio::spawn(async move {
        let incoming = server.accept().await.expect("accept");
        let conn = incoming.await.expect("handshake");
        let (send, recv) = conn.accept_bi().await.expect("accept_bi");
        echo_server_stream(send, recv, CONTROL_MAX).await.expect("echo");
    });

    let client = client_endpoint(&client_tls, &server_tls.cert_der).unwrap();
    let reply = echo_client(&client, bound, b"ping-veon", CONTROL_MAX)
        .await
        .unwrap();
    assert_eq!(reply, b"ping-veon");
    server_task.await.unwrap();
}

#[tokio::test]
async fn wrong_pinned_cert_is_rejected() {
    let server_id = Identity::generate();
    let client_id = Identity::generate();
    let other = Identity::generate();
    let server_tls = tls_identity(&server_id).unwrap();
    let client_tls = tls_identity(&client_id).unwrap();
    let wrong_client_tls = tls_identity(&other).unwrap();

    let addr: SocketAddr = "127.0.0.1:0".parse().unwrap();
    // server expects client_tls, but client presents wrong_client_tls
    let server = server_endpoint(addr, &server_tls, &client_tls.cert_der).unwrap();
    let bound = server.local_addr().unwrap();

    let server_task = tokio::spawn(async move {
        if let Some(incoming) = server.accept().await {
            let _ = incoming.await; // expected to fail
        }
    });

    let client = client_endpoint(&wrong_client_tls, &server_tls.cert_der).unwrap();
    let res = echo_client(&client, bound, b"nope", CONTROL_MAX).await;
    assert!(res.is_err(), "wrong client cert must be rejected");
    server_task.await.unwrap();
}
