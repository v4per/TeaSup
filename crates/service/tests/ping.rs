use std::net::SocketAddr;

use prost::Message;
use teasup_common::limits::CONTROL_MAX;
use teasup_crypto::TlsIdentity;
use teasup_protocol::{action, module};
use teasup_service::{dispatch, load_identities, serve_connection};
use teasup_transport::{client_endpoint, connect, framing, server_endpoint};

#[test]
fn dispatch_ping_returns_pong() {
    let env = teasup_protocol::request(module::SYSTEM, action::PING, b"".to_vec());
    let resp = dispatch(&env, b"");
    assert_eq!(resp.request_id, env.request_id);
    match resp.body {
        Some(teasup_protocol::pb::envelope::Body::Response(r)) => {
            assert_eq!(r.code, 0);
            assert_eq!(r.message, "pong");
        }
        _ => panic!("expected response"),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn quic_service_ping_roundtrip() {
    let dir = std::env::temp_dir().join(format!("teasup-svc-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let (service_id, master_id) = load_identities(&dir).unwrap();
    let service_tls = TlsIdentity::from_identity(&service_id).unwrap();
    let master_tls = TlsIdentity::from_identity(&master_id).unwrap();

    let addr: SocketAddr = "127.0.0.1:0".parse().unwrap();
    let ep = server_endpoint(addr, &service_tls, &master_tls.cert_der).unwrap();
    let bound = ep.local_addr().unwrap();

    let server = tokio::spawn(async move {
        if let Some(incoming) = ep.accept().await {
            if let Ok(conn) = incoming.await {
                serve_connection(conn).await;
            }
        }
    });

    let client = client_endpoint(&master_tls, &service_tls.cert_der).unwrap();
    let conn = connect(&client, bound).await.unwrap();
    let (mut send, mut recv) = conn.open_bi().await.unwrap();
    let env = teasup_protocol::request(module::SYSTEM, action::PING, b"ping".to_vec());
    let mut bytes = Vec::new();
    env.encode(&mut bytes).unwrap();
    framing::write_frame(&mut send, &bytes, CONTROL_MAX)
        .await
        .unwrap();
    send.finish().unwrap();
    let reply = tokio::time::timeout(
        std::time::Duration::from_secs(10),
        framing::read_frame(&mut recv, CONTROL_MAX),
    )
    .await
    .expect("read timeout")
    .unwrap();
    let resp = teasup_protocol::Envelope::decode(reply.as_slice()).unwrap();
    match resp.body {
        Some(teasup_protocol::pb::envelope::Body::Response(r)) => assert_eq!(r.message, "pong"),
        _ => panic!("expected response"),
    }
    conn.close(0u32.into(), b"done");
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), server).await;
}
