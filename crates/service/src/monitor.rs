use super::*;
use teasup_ipc::{pipe, pipe_name, recv_frame, recv_output, send_frame};
use teasup_protocol::{
    pb::{envelope, ipc_frame::Body},
    IpcFrame,
};
use tokio::{
    sync::Semaphore,
    time::{timeout, Duration},
};
use uuid::Uuid;

/// One active capture session on this host (the preview connection holds it
/// until it closes); a second concurrent capture is rejected as busy.
static SLOT: Semaphore = Semaphore::const_new(1);

/// Start a worker in `sid` and exchange the first request. `interactive` selects
/// plain child spawn (same session) vs. WTS/winlogon spawn (Session 0 service).
async fn start(
    env: &Envelope,
    sid: u32,
    interactive: bool,
) -> anyhow::Result<(
    session::Worker,
    tokio::net::windows::named_pipe::NamedPipeServer,
    Envelope,
)> {
    let name = pipe_name(sid, &Uuid::new_v4().to_string());
    let token = Uuid::new_v4().to_string();
    let mut server = pipe::create_server(&name)?;
    let mut child = session::spawn_worker(sid, &name, interactive).await?;
    child.write_token(&token).await?;
    pipe::accept(&server).await?;
    let pid = pipe::client_pid(&server)?;
    anyhow::ensure!(
        pid == child.pid(),
        "worker pid mismatch: pipe {pid}, spawned {}",
        child.pid()
    );
    let Some(Body::Envelope(hello)) = recv_frame(&mut server).await?.body else {
        anyhow::bail!("missing hello")
    };
    anyhow::ensure!(
        hello.module == module::SYSTEM
            && hello.action == action::HELLO
            && hello.meta.get("session_id") == Some(&sid.to_string())
            && matches!(hello.body,Some(envelope::Body::Request(ref r)) if r.payload==token.as_bytes()),
        "invalid worker"
    );
    send_frame(
        &mut server,
        &IpcFrame {
            seq: 1,
            body: Some(Body::Envelope(env.clone())),
        },
    )
    .await?;
    let Some(Body::Envelope(reply)) = recv_frame(&mut server).await?.body else {
        anyhow::bail!("missing response")
    };
    anyhow::ensure!(reply.request_id == env.request_id, "wrong response");
    Ok((child, server, reply))
}

/// One-shot request in a short-lived worker for `sid` (e.g. `capture.monitors`).
pub async fn call(env: Envelope, sid: u32) -> Envelope {
    let interactive = is_interactive();
    match timeout(Duration::from_secs(8), start(&env, sid, interactive)).await {
        Ok(Ok((_child, _pipe, reply))) => reply,
        Ok(Err(e)) => {
            tracing::warn!("worker call failed: {e}");
            teasup_protocol::response(&env.request_id, -1, "worker unavailable", vec![])
        }
        Err(_) => teasup_protocol::response(&env.request_id, -1, "worker timeout", vec![]),
    }
}

pub async fn relay(conn: quinn::Connection, mut send: quinn::SendStream, env: Envelope, sid: u32) {
    let interactive = is_interactive();
    let stream = async {
        let permit = SLOT.try_acquire();
        let startup = if permit.is_ok() {
            match timeout(Duration::from_secs(8), start(&env, sid, interactive)).await {
                Ok(Ok(v)) => Some(v),
                err => {
                    tracing::warn!("monitor worker startup failed: {:?}", err.err());
                    None
                }
            }
        } else {
            None
        };
        let Some((_child, mut pipe, reply)) = startup else {
            let msg = if permit.is_err() {
                "monitor busy"
            } else {
                "worker unavailable"
            };
            let error = teasup_protocol::response(&env.request_id, -1, msg, vec![]);
            framing::write_frame(&mut send, &encode(&error)?, CONTROL_MAX).await?;
            let _ = send.finish();
            return Ok::<(), Error>(());
        };
        framing::write_frame(&mut send, &encode(&reply)?, CONTROL_MAX).await?;
        let _ = send.finish();
        if !matches!(reply.body,Some(envelope::Body::Response(r)) if r.code==0) {
            return Ok(());
        }
        loop {
            let Some(Body::Media(media)) = recv_output(&mut pipe).await?.body else {
                return Err(Error::Internal("worker stopped".into()));
            };
            teasup_transport::send_media_once(
                &conn,
                &media.encode_to_vec(),
                teasup_common::limits::MEDIA_MAX,
            )
            .await?;
        }
    };
    tokio::select! {
        _=conn.closed()=>{},
        result=stream=>if let Err(e)=result {tracing::warn!("monitor: {e}");conn.close(1u32.into(),b"monitor failed");}
    }
}

/// True when the service itself runs in an interactive session (`--monitor`).
fn is_interactive() -> bool {
    let mut sid = 0u32;
    unsafe { windows::Win32::System::RemoteDesktop::ProcessIdToSessionId(std::process::id(), &mut sid) }
        .is_ok()
        && sid != 0
}
