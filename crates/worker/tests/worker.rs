use prost::Message;
use teasup_protocol::{action, module};
use teasup_worker::{dispatch, hello_frame, is_allowed, serve_stream, WorkerConfig};

#[test]
fn allow_list_is_session_scoped() {
    assert!(is_allowed(module::CAPTURE));
    assert!(is_allowed(module::INPUT));
    assert!(is_allowed(module::WINDOWS));
    assert!(!is_allowed(module::USB));
    assert!(!is_allowed(module::NETWORK));
    assert!(!is_allowed(module::TERMINAL));
    assert!(!is_allowed(module::POWER));
    assert!(!is_allowed(module::TRAFFIC));
}

#[test]
fn dispatch_rejects_host_module() {
    let env = teasup_protocol::request(module::USB, action::SET_BLOCKED, b"x".to_vec());
    let resp = dispatch(&env, b"x");
    match resp.body {
        Some(teasup_protocol::pb::envelope::Body::Response(r)) => assert_eq!(r.code, -1),
        _ => panic!("expected response"),
    }
}

#[test]
fn unimplemented_file_transfer_never_reports_success() {
    let env = teasup_protocol::request(module::FILES, "distribute", vec![]);
    match dispatch(&env, b"").body {
        Some(teasup_protocol::pb::envelope::Body::Response(r)) => assert_eq!(r.code, -1),
        _ => panic!("expected response"),
    }
}

#[test]
fn classroom_without_session_never_reports_success() {
    let env = teasup_protocol::request(module::CLASSROOM, action::REGISTER_PROMPT, vec![]);
    assert!(matches!(dispatch(&env, &[]).body,
        Some(teasup_protocol::pb::envelope::Body::Response(r)) if r.code == -1));
}

#[tokio::test]
async fn classroom_state_is_validated_and_scoped_to_ipc_connection() {
    use teasup_protocol::{
        pb::{envelope::Body, ipc_frame},
        ClassroomHelp, ClassroomName, ClassroomStatus, IpcFrame,
    };
    async fn call(
        stream: &mut tokio::io::DuplexStream,
        action_name: &str,
        payload: Vec<u8>,
    ) -> teasup_protocol::Response {
        let env = teasup_protocol::request(module::CLASSROOM, action_name, payload);
        teasup_ipc::send_frame(
            stream,
            &IpcFrame {
                seq: 1,
                body: Some(ipc_frame::Body::Envelope(env)),
            },
        )
        .await
        .unwrap();
        let reply = teasup_ipc::recv_frame(stream).await.unwrap();
        match reply.body.unwrap() {
            ipc_frame::Body::Envelope(env) => match env.body.unwrap() {
                Body::Response(response) => response,
                _ => panic!("expected response"),
            },
            _ => panic!("expected envelope"),
        }
    }
    async fn connection() -> (tokio::io::DuplexStream, tokio::task::JoinHandle<()>) {
        let (client, worker) = tokio::io::duplex(8192);
        let task = tokio::spawn(async move {
            let cfg = WorkerConfig {
                session_id: 1,
                pipe: String::new(),
                token: "test".into(),
            };
            serve_stream(worker, &cfg).await.unwrap();
        });
        (client, task)
    }
    let (mut client, task) = connection().await;
    teasup_ipc::recv_frame(&mut client).await.unwrap();
    let r = call(
        &mut client,
        action::REGISTER_SUBMIT,
        ClassroomName {
            name: " Иван Иванов ".into(),
        }
        .encode_to_vec(),
    )
    .await;
    assert_eq!(
        ClassroomStatus::decode(r.payload.as_slice())
            .unwrap()
            .display_name,
        "Иван Иванов"
    );
    let r = call(
        &mut client,
        action::HELP_REQUEST,
        ClassroomHelp {
            text: "Помогите".into(),
        }
        .encode_to_vec(),
    )
    .await;
    assert!(
        ClassroomStatus::decode(r.payload.as_slice())
            .unwrap()
            .help_pending
    );
    assert_eq!(
        call(
            &mut client,
            action::SET_DISPLAY_NAME,
            ClassroomName { name: "\n".into() }.encode_to_vec()
        )
        .await
        .code,
        -1
    );
    assert_eq!(call(&mut client, action::REGISTER_PROMPT, vec![]).await.code, -1);
    let r = call(&mut client, action::HELP_CLEAR, vec![]).await;
    let status = ClassroomStatus::decode(r.payload.as_slice()).unwrap();
    assert!(!status.help_pending);
    assert_eq!(status.display_name, "Иван Иванов");
    drop(client);
    task.await.unwrap();
    let (mut client, task) = connection().await;
    teasup_ipc::recv_frame(&mut client).await.unwrap();
    let r = call(&mut client, action::STATUS, vec![]).await;
    assert_eq!(
        ClassroomStatus::decode(r.payload.as_slice())
            .unwrap()
            .display_name,
        ""
    );
    drop(client);
    task.await.unwrap();
}

#[test]
fn dispatch_accepts_capture_start() {
    let env = teasup_protocol::request(module::CAPTURE, action::START, b"s|MONITOR|320|3".to_vec());
    let resp = dispatch(&env, b"s|MONITOR|320|3");
    match resp.body {
        Some(teasup_protocol::pb::envelope::Body::Response(r)) => {
            assert_eq!(r.code, 0);
            assert_eq!(r.message, "started");
        }
        _ => panic!("expected response"),
    }
}

#[test]
fn dispatch_lists_monitors() {
    let env = teasup_protocol::request(module::CAPTURE, action::MONITORS, vec![]);
    let resp = dispatch(&env, b"");
    match resp.body {
        Some(teasup_protocol::pb::envelope::Body::Response(r)) => {
            assert_eq!(r.code, 0);
            for line in String::from_utf8(r.payload).unwrap().lines() {
                let f: Vec<_> = line.split('|').collect();
                assert_eq!(f.len(), 7, "{line}");
                assert!(f[1].parse::<u32>().unwrap() > 0, "{line}");
                assert!(f[2].parse::<u32>().unwrap() > 0, "{line}");
            }
        }
        _ => panic!("expected response"),
    }
}

#[test]
fn dispatch_handles_input_lock_commands_without_hooks() {
    let env = teasup_protocol::request(module::INPUT, action::LOCK, b"opaque".to_vec());
    match dispatch(&env, b"opaque").body {
        Some(teasup_protocol::pb::envelope::Body::Response(r)) => {
            assert_eq!(r.code, -1);
            assert_eq!(r.message, "expected TRANSPARENT or OPAQUE");
        }
        _ => panic!("expected response"),
    }
    let env = teasup_protocol::request(module::INPUT, action::UNLOCK, vec![]);
    match dispatch(&env, b"").body {
        Some(teasup_protocol::pb::envelope::Body::Response(r)) => assert_eq!(r.code, 0),
        _ => panic!("expected response"),
    }
    let env = teasup_protocol::request(module::INPUT, action::STATE, vec![]);
    match dispatch(&env, b"").body {
        Some(teasup_protocol::pb::envelope::Body::Response(r)) => {
            assert_eq!(r.code, 0);
            assert_eq!(r.payload, b"unlocked");
        }
        _ => panic!("expected response"),
    }
    let env = teasup_protocol::request(module::INPUT, action::INJECT, vec![0xFF]);
    match dispatch(&env, &[0xFF]).body {
        Some(teasup_protocol::pb::envelope::Body::Response(r)) => assert_eq!(r.code, -1),
        _ => panic!("expected response"),
    }
}

#[test]
fn hello_frame_carries_session_and_token() {
    let f = hello_frame(3, "tok-123");
    match f.body {
        Some(teasup_protocol::pb::ipc_frame::Body::Envelope(env)) => {
            assert_eq!(env.module, module::SYSTEM);
            assert_eq!(env.action, action::HELLO);
            assert_eq!(env.meta.get("session_id").map(String::as_str), Some("3"));
            match env.body {
                Some(teasup_protocol::pb::envelope::Body::Request(r)) => assert_eq!(r.payload, b"tok-123"),
                _ => panic!("expected request"),
            }
        }
        _ => panic!("expected envelope"),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn worker_serve_handshake_and_request() {
    use tokio::net::windows::named_pipe::ServerOptions;
    let name = format!(r"\\.\pipe\teasup-worker-test-{}-{}", std::process::id(), 555);
    let server = ServerOptions::new()
        .first_pipe_instance(true)
        .create(&name)
        .unwrap();
    let name_for_client = name.clone();

    let _client = tokio::spawn(async move {
        let mut c = loop {
            match tokio::net::windows::named_pipe::ClientOptions::new().open(&name_for_client) {
                Ok(c) => break c,
                Err(_) => tokio::time::sleep(std::time::Duration::from_millis(20)).await,
            }
        };
        let cfg = WorkerConfig {
            session_id: 1,
            pipe: name_for_client,
            token: "tok".into(),
        };
        serve_stream(&mut c, &cfg).await.unwrap();
    });

    server.connect().await.unwrap();
    let mut srv = server;
    // 1. hello
    let hello = teasup_ipc::recv_frame(&mut srv).await.unwrap();
    let env = match hello.body.unwrap() {
        teasup_protocol::pb::ipc_frame::Body::Envelope(e) => e,
        _ => panic!("expected envelope"),
    };
    assert_eq!(env.action, action::HELLO);
    assert_eq!(env.meta.get("session_id").map(String::as_str), Some("1"));

    // 2. capture.monitors is answered by dispatch (not treated as start/stop)
    let mon = teasup_protocol::request(module::CAPTURE, action::MONITORS, vec![]);
    let frame = teasup_protocol::IpcFrame {
        seq: 1,
        body: Some(teasup_protocol::pb::ipc_frame::Body::Envelope(mon)),
    };
    teasup_ipc::send_frame(&mut srv, &frame).await.unwrap();
    let reply = teasup_ipc::recv_frame(&mut srv).await.unwrap();
    let resp = match reply.body.unwrap() {
        teasup_protocol::pb::ipc_frame::Body::Envelope(e) => e,
        _ => panic!("expected envelope"),
    };
    match resp.body {
        Some(teasup_protocol::pb::envelope::Body::Response(r)) => assert_eq!(r.code, 0, "{}", r.message),
        _ => panic!("expected response"),
    }

    // 3. send capture.start request
    let req = teasup_protocol::request(module::CAPTURE, action::START, b"s|MONITOR|320|3".to_vec());
    let bytes = req.encode_to_vec();
    let frame = teasup_protocol::IpcFrame {
        seq: 2,
        body: Some(teasup_protocol::pb::ipc_frame::Body::Envelope(
            teasup_protocol::Envelope::decode(bytes.as_slice()).unwrap(),
        )),
    };
    teasup_ipc::send_frame(&mut srv, &frame).await.unwrap();
    let reply = teasup_ipc::recv_frame(&mut srv).await.unwrap();
    let resp = match reply.body.unwrap() {
        teasup_protocol::pb::ipc_frame::Body::Envelope(e) => e,
        _ => panic!("expected envelope"),
    };
    match resp.body {
        Some(teasup_protocol::pb::envelope::Body::Response(r)) => assert_eq!(r.message, "started"),
        _ => panic!("expected response"),
    }
}
