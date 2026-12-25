use std::net::SocketAddr;

use prost::Message;
use teasup_common::limits::CONTROL_MAX;
use teasup_crypto::{store, TlsIdentity};
use teasup_protocol::{action, module};
use teasup_service::{dispatch, load_identities, serve_connection, Auth};
use teasup_transport::{authenticate, client_endpoint, connect, framing, server_endpoint};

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

async fn input_ask(
    conn: &quinn::Connection,
    action_name: &str,
    payload: Vec<u8>,
) -> teasup_protocol::Envelope {
    let (mut send, mut recv) = conn.open_bi().await.unwrap();
    let env = teasup_protocol::request(module::INPUT, action_name, payload);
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
    teasup_protocol::Envelope::decode(reply.as_slice()).unwrap()
}

async fn spawn_server(
    dir: &std::path::Path,
) -> (SocketAddr, TlsIdentity, TlsIdentity, tokio::task::JoinHandle<()>) {
    let (service_id, master_id) = load_identities(&dir.to_path_buf()).unwrap();
    let service_tls = TlsIdentity::from_identity(&service_id).unwrap();
    let master_tls = TlsIdentity::from_identity(&master_id).unwrap();
    let addr: SocketAddr = "127.0.0.1:0".parse().unwrap();
    let ep = server_endpoint(addr, &service_tls, &master_tls.cert_der).unwrap();
    let bound = ep.local_addr().unwrap();
    let auth = Auth::new(dir, &master_id).unwrap();
    let lock = std::sync::Arc::new(teasup_service::reconcile::Reconcile::new(
        dir.join("state.json"),
        None,
    ));
    let audit = teasup_service::audit::Audit::new(dir);
    let host = teasup_service::Host {
        auth,
        audit,
        keys_dir: dir.to_path_buf(),
    };
    let server = tokio::spawn(async move {
        if let Some(incoming) = ep.accept().await {
            if let Ok(conn) = incoming.await {
                serve_connection(conn, host, None, lock).await;
            }
        }
    });
    (bound, service_tls, master_tls, server)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn quic_service_ping_roundtrip() {
    let dir = std::env::temp_dir().join(format!("teasup-svc-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let (bound, service_tls, master_tls, server) = spawn_server(&dir).await;

    let client = client_endpoint(&master_tls, &service_tls.cert_der).unwrap();
    let conn = connect(&client, bound).await.unwrap();

    // A request before auth.hello is denied.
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
        Some(teasup_protocol::pb::envelope::Body::Response(r)) => assert_eq!(r.message, "AUTH_DENIED"),
        _ => panic!("expected response"),
    }

    // After hello the master may ping.
    let master_id = store::load_seed(&dir.join("master.seed").to_string_lossy()).unwrap();
    let fp = teasup_crypto::Identity::from_seed(master_id).fingerprint();
    authenticate(&conn, &fp).await.unwrap();
    let (mut send, mut recv) = conn.open_bi().await.unwrap();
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

    // With session = None (SCM mode) capture.monitors is routed to the active
    // interactive session, not rejected as unsupported; here it ends without a
    // worker binary ("worker unavailable") or, in Session 0, "no active session".
    let (mut send, mut recv) = conn.open_bi().await.unwrap();
    let capture = teasup_protocol::request(module::CAPTURE, action::MONITORS, vec![]);
    let mut capture_bytes = Vec::new();
    capture.encode(&mut capture_bytes).unwrap();
    framing::write_frame(&mut send, &capture_bytes, CONTROL_MAX)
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
        Some(teasup_protocol::pb::envelope::Body::Response(r)) => assert!(
            r.code == 0
                || matches!(
                    r.message.as_str(),
                    "no active session" | "worker unavailable" | "worker timeout"
                ),
            "unexpected: {} {}",
            r.code,
            r.message
        ),
        _ => panic!("expected response"),
    }

    // input.inject with no active capture worker reaches the relay registry and
    // is refused there, not as an unsupported module action.
    let (mut send, mut recv) = conn.open_bi().await.unwrap();
    let inject = teasup_protocol::request(module::INPUT, action::INJECT, vec![1, 2, 3]);
    let mut inject_bytes = Vec::new();
    inject.encode(&mut inject_bytes).unwrap();
    framing::write_frame(&mut send, &inject_bytes, CONTROL_MAX)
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
        Some(teasup_protocol::pb::envelope::Body::Response(r)) => {
            assert_eq!(r.code, -1);
            assert_eq!(r.message, "no active capture session");
        }
        _ => panic!("expected response"),
    }

    // input.state is read-only and input.lock rejects unknown mode text without
    // touching any hooks (no physical input is locked by this test).
    let state = input_ask(&conn, action::STATE, vec![]).await;
    let bad_lock = input_ask(&conn, action::LOCK, b"opaque".to_vec()).await;
    match state.body {
        Some(teasup_protocol::pb::envelope::Body::Response(r)) => {
            assert_eq!(r.code, 0);
            assert_eq!(r.message, "state");
            assert_eq!(r.payload, b"unlocked");
        }
        _ => panic!("expected response"),
    }
    match bad_lock.body {
        Some(teasup_protocol::pb::envelope::Body::Response(r)) => {
            assert_eq!(r.code, -1);
            assert_eq!(r.message, "expected TRANSPARENT or OPAQUE");
        }
        _ => panic!("expected response"),
    }

    conn.close(0u32.into(), b"done");
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), server).await;
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn unknown_master_key_gets_auth_denied() {
    let dir = std::env::temp_dir().join(format!("teasup-svc-denied-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let (bound, service_tls, master_tls, _server) = spawn_server(&dir).await;

    let client = client_endpoint(&master_tls, &service_tls.cert_der).unwrap();
    let conn = connect(&client, bound).await.unwrap();
    let stranger = teasup_crypto::Identity::generate();
    let err = authenticate(&conn, &stranger.fingerprint()).await.unwrap_err();
    assert!(err.to_string().contains("AUTH_DENIED"), "unexpected: {err}");
    conn.close(0u32.into(), b"done");
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn allowed_masters_file_overrides_pinned_master() {
    let dir = std::env::temp_dir().join(format!("teasup-svc-allow-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    // Allow only a stranger: the pinned master is now denied.
    std::fs::create_dir_all(&dir).unwrap();
    let stranger = teasup_crypto::Identity::generate();
    std::fs::write(
        dir.join("allowed_masters.txt"),
        format!("{}\n", stranger.fingerprint()),
    )
    .unwrap();
    let (bound, service_tls, master_tls, _server) = spawn_server(&dir).await;

    let client = client_endpoint(&master_tls, &service_tls.cert_der).unwrap();
    let conn = connect(&client, bound).await.unwrap();
    let master_id = store::load_seed(&dir.join("master.seed").to_string_lossy()).unwrap();
    let fp = teasup_crypto::Identity::from_seed(master_id).fingerprint();
    let err = authenticate(&conn, &fp).await.unwrap_err();
    assert!(err.to_string().contains("AUTH_DENIED"), "unexpected: {err}");
    conn.close(0u32.into(), b"done");
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn terminal_requires_privileged_master() {
    let dir = std::env::temp_dir().join(format!("teasup-svc-term-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    // The pinned master is allowed to connect but is not privileged.
    let master_id =
        teasup_crypto::store::load_or_create_identity(&dir.join("master.seed").to_string_lossy()).unwrap();
    std::fs::write(
        dir.join("allowed_masters.txt"),
        format!("{}\n", master_id.fingerprint()),
    )
    .unwrap();
    let (bound, service_tls, master_tls, _server) = spawn_server(&dir).await;
    let client = client_endpoint(&master_tls, &service_tls.cert_der).unwrap();
    let conn = connect(&client, bound).await.unwrap();
    authenticate(&conn, &master_id.fingerprint()).await.unwrap();

    let (mut send, mut recv) = conn.open_bi().await.unwrap();
    let env = teasup_protocol::request(module::TERMINAL, action::EXEC, Vec::new());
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
        Some(teasup_protocol::pb::envelope::Body::Response(r)) => {
            assert_eq!(r.code, -1);
            assert_eq!(r.message, "forbidden: privileged master required");
        }
        _ => panic!("expected response"),
    }
    conn.close(0u32.into(), b"done");
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn file_distribution_requires_privileged_master() {
    let dir = std::env::temp_dir().join(format!("teasup-svc-file-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let master_id =
        teasup_crypto::store::load_or_create_identity(&dir.join("master.seed").to_string_lossy()).unwrap();
    std::fs::write(
        dir.join("allowed_masters.txt"),
        format!("{}\n", master_id.fingerprint()),
    )
    .unwrap();
    let (bound, service_tls, master_tls, _server) = spawn_server(&dir).await;
    let client = client_endpoint(&master_tls, &service_tls.cert_der).unwrap();
    let conn = connect(&client, bound).await.unwrap();
    authenticate(&conn, &master_id.fingerprint()).await.unwrap();
    let (mut send, mut recv) = conn.open_bi().await.unwrap();
    let env = teasup_protocol::request(module::FILES, "distribute", vec![]);
    framing::write_frame(&mut send, &env.encode_to_vec(), CONTROL_MAX)
        .await
        .unwrap();
    let reply = framing::read_frame(&mut recv, CONTROL_MAX).await.unwrap();
    let resp = teasup_protocol::Envelope::decode(reply.as_slice()).unwrap();
    assert!(
        matches!(resp.body, Some(teasup_protocol::pb::envelope::Body::Response(r)) if r.code == -1 && r.message == "forbidden: privileged master required")
    );
    conn.close(0u32.into(), b"done");
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn network_mutation_is_disabled_for_privileged_master() {
    let dir = std::env::temp_dir().join(format!("teasup-svc-network-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    // Even a privileged master must not change host networking yet.
    let master_id =
        teasup_crypto::store::load_or_create_identity(&dir.join("master.seed").to_string_lossy()).unwrap();
    std::fs::write(
        dir.join("allowed_masters.txt"),
        format!("{} privileged\n", master_id.fingerprint()),
    )
    .unwrap();
    let (bound, service_tls, master_tls, _server) = spawn_server(&dir).await;
    let client = client_endpoint(&master_tls, &service_tls.cert_der).unwrap();
    let conn = connect(&client, bound).await.unwrap();
    authenticate(&conn, &master_id.fingerprint()).await.unwrap();

    let (mut send, mut recv) = conn.open_bi().await.unwrap();
    let env = teasup_protocol::request(module::NETWORK, action::BLOCK_INTERNET, Vec::new());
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
        Some(teasup_protocol::pb::envelope::Body::Response(r)) => {
            assert_eq!(r.code, -1);
            assert_eq!(r.message, "network control unavailable: recovery not implemented");
        }
        _ => panic!("expected response"),
    }
    conn.close(0u32.into(), b"done");
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn traffic_requires_privileged_master() {
    let dir = std::env::temp_dir().join(format!("teasup-svc-traffic-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let master_id =
        teasup_crypto::store::load_or_create_identity(&dir.join("master.seed").to_string_lossy()).unwrap();
    std::fs::write(
        dir.join("allowed_masters.txt"),
        format!("{}\n", master_id.fingerprint()),
    )
    .unwrap();
    let (bound, service_tls, master_tls, _server) = spawn_server(&dir).await;
    let client = client_endpoint(&master_tls, &service_tls.cert_der).unwrap();
    let conn = connect(&client, bound).await.unwrap();
    authenticate(&conn, &master_id.fingerprint()).await.unwrap();

    let (mut send, mut recv) = conn.open_bi().await.unwrap();
    let env = teasup_protocol::request(module::TRAFFIC, action::SNAPSHOT, Vec::new());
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
        Some(teasup_protocol::pb::envelope::Body::Response(r)) => {
            assert_eq!(r.code, -1);
            assert_eq!(r.message, "forbidden: privileged master required");
        }
        _ => panic!("expected response"),
    }
    conn.close(0u32.into(), b"done");
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn traffic_snapshot_returns_report_for_privileged_master() {
    let dir = std::env::temp_dir().join(format!("teasup-svc-traffic-ok-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let master_id =
        teasup_crypto::store::load_or_create_identity(&dir.join("master.seed").to_string_lossy()).unwrap();
    std::fs::write(
        dir.join("allowed_masters.txt"),
        format!("{} privileged\n", master_id.fingerprint()),
    )
    .unwrap();
    let (bound, service_tls, master_tls, _server) = spawn_server(&dir).await;
    let client = client_endpoint(&master_tls, &service_tls.cert_der).unwrap();
    let conn = connect(&client, bound).await.unwrap();
    authenticate(&conn, &master_id.fingerprint()).await.unwrap();

    let (mut send, mut recv) = conn.open_bi().await.unwrap();
    let env = teasup_protocol::request(module::TRAFFIC, action::SNAPSHOT, Vec::new());
    let mut bytes = Vec::new();
    env.encode(&mut bytes).unwrap();
    framing::write_frame(&mut send, &bytes, CONTROL_MAX)
        .await
        .unwrap();
    send.finish().unwrap();
    let reply = tokio::time::timeout(
        std::time::Duration::from_secs(20),
        framing::read_frame(&mut recv, CONTROL_MAX),
    )
    .await
    .expect("read timeout")
    .unwrap();
    let resp = teasup_protocol::Envelope::decode(reply.as_slice()).unwrap();
    match resp.body {
        Some(teasup_protocol::pb::envelope::Body::Response(r)) => {
            assert_eq!(r.code, 0, "{}", r.message);
            let report = teasup_protocol::TrafficReport::decode(r.payload.as_slice()).unwrap();
            assert!(report.ts_ms > 0);
            assert!(report.apps.len() <= report.top_n as usize);
            assert!(report.sites.len() <= report.top_n as usize);
        }
        _ => panic!("expected response"),
    }
    conn.close(0u32.into(), b"done");
    let _ = std::fs::remove_dir_all(&dir);
}
