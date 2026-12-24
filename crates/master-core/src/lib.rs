//! Master core: agent registry, connection pool and typed commands to agents.
//!
//! Trust boundary: the webview only reaches the network through the narrow
//! Tauri commands in the `teasup-master` crate; all crypto lives here.

use std::collections::HashMap;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

use prost::Message;
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;

use teasup_common::{
    limits::{CONTROL_MAX, MEDIA_MAX},
    Error, Result,
};
use teasup_crypto::{store, Identity, TlsIdentity};
use teasup_protocol::{action, module, Envelope, MediaFrame};
use teasup_transport::{client_endpoint, connect, framing};

/// An agent known to the master (persisted by device_id).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AgentEntry {
    pub id: String,
    pub name: String,
    pub address: String,
    pub port: u16,
    pub fingerprint: String,
    pub trusted: bool,
}

/// Result of a `ping` probe.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PingResult {
    pub ok: bool,
    pub message: String,
}

/// Master state: identities, pinned peer cert, agent registry, live connections.
pub struct MasterCore {
    keys_dir: PathBuf,
    master_id: Identity,
    master_tls: TlsIdentity,
    /// Pinned service certificate (DER) the master accepts.
    pinned_service_cert: Option<Vec<u8>>,
    agents: Arc<Mutex<HashMap<String, AgentEntry>>>,
    conns: Arc<Mutex<HashMap<String, quinn::Connection>>>,
}

impl MasterCore {
    /// Create from a keys dir containing `master.seed` and `service.seed`/`service.crt`.
    pub fn new(keys_dir: impl Into<PathBuf>) -> Result<Self> {
        let keys_dir = keys_dir.into();
        std::fs::create_dir_all(&keys_dir).map_err(Error::Io)?;
        let master_id = store::load_or_create_identity(&keys_dir.join("master.seed").to_string_lossy())?;
        let master_tls = TlsIdentity::from_identity(&master_id)?;

        // Pin the service cert if present next to the seeds.
        let cert_path = keys_dir.join("service.crt");
        let pinned_service_cert = if cert_path.exists() {
            Some(std::fs::read(&cert_path).map_err(Error::Io)?)
        } else {
            let sid = store::load_or_create_identity(&keys_dir.join("service.seed").to_string_lossy())?;
            Some(TlsIdentity::from_identity(&sid)?.cert_der)
        };

        Ok(Self {
            keys_dir,
            master_id,
            master_tls,
            pinned_service_cert,
            agents: Arc::new(Mutex::new(HashMap::new())),
            conns: Arc::new(Mutex::new(HashMap::new())),
        })
    }

    pub fn fingerprint(&self) -> String {
        self.master_id.fingerprint()
    }

    pub fn keys_dir(&self) -> &PathBuf {
        &self.keys_dir
    }

    /// Register or update an agent in the in-memory registry.
    pub async fn upsert_agent(&self, entry: AgentEntry) {
        self.agents.lock().await.insert(entry.id.clone(), entry);
    }

    /// List known agents.
    pub async fn list_agents(&self) -> Vec<AgentEntry> {
        let map = self.agents.lock().await;
        let mut v: Vec<_> = map.values().cloned().collect();
        v.sort_by(|a, b| a.name.cmp(&b.name));
        v
    }

    /// Open (or reuse) a QUIC connection to `addr` pinned to the service cert.
    pub async fn connection(&self, id: &str, addr: SocketAddr) -> Result<quinn::Connection> {
        if let Some(conn) = self.conns.lock().await.get(id) {
            if conn.close_reason().is_none() {
                return Ok(conn.clone());
            }
        }
        let pinned = self
            .pinned_service_cert
            .as_ref()
            .ok_or_else(|| Error::Crypto("no pinned service cert".into()))?;
        let ep = client_endpoint(&self.master_tls, pinned)?;
        let conn = connect(&ep, addr).await?;
        self.conns.lock().await.insert(id.to_string(), conn.clone());
        Ok(conn)
    }

    /// Send one request envelope over a fresh bi-stream and await its response.
    pub async fn request(&self, conn: &quinn::Connection, env: &Envelope) -> Result<Envelope> {
        let (mut send, mut recv) = conn
            .open_bi()
            .await
            .map_err(|e| Error::Transport(e.to_string()))?;
        let mut bytes = Vec::new();
        env.encode(&mut bytes)
            .map_err(|e| Error::Protocol(e.to_string()))?;
        framing::write_frame(&mut send, &bytes, CONTROL_MAX).await?;
        send.finish().map_err(|e| Error::Transport(e.to_string()))?;
        let reply = framing::read_frame(&mut recv, CONTROL_MAX).await?;
        Envelope::decode(reply.as_slice()).map_err(|e| Error::Protocol(e.to_string()))
    }

    /// Separate transport lifetime: closing the preview never closes a ping connection.
    pub async fn monitor(&self, addr: SocketAddr) -> Result<Monitor> {
        let pin = self
            .pinned_service_cert
            .as_deref()
            .ok_or_else(|| Error::Crypto("missing pin".into()))?;
        let ep = client_endpoint(&self.master_tls, pin)?;
        let monitor = Monitor(connect(&ep, addr).await?);
        start_capture(self, &monitor.0, "preview", "MONITOR", 480, 3).await?;
        Ok(monitor)
    }

    /// Ping an agent by address; returns `ok` and the response message.
    pub async fn ping(&self, id: &str, addr: SocketAddr) -> Result<PingResult> {
        let conn = self.connection(id, addr).await?;
        let env = teasup_protocol::request(module::SYSTEM, action::PING, b"".to_vec());
        let resp = self.request(&conn, &env).await?;
        match resp.body {
            Some(teasup_protocol::pb::envelope::Body::Response(r)) => Ok(PingResult {
                ok: r.code == 0,
                message: r.message,
            }),
            _ => Ok(PingResult {
                ok: false,
                message: "unexpected response".into(),
            }),
        }
    }
}

/// Discover agents on the LAN (UDP broadcast + mDNS) and upsert them.
pub async fn discover_agents(core: &MasterCore, timeout_ms: u64) -> Vec<AgentEntry> {
    let mut found = Vec::new();
    let dur = std::time::Duration::from_millis(timeout_ms);
    let broadcast = teasup_discovery::discover_broadcast(dur);
    let mdns = teasup_discovery::mdns::browse(dur);
    for a in broadcast.into_iter().chain(mdns) {
        if a.id.is_empty() && a.name.is_empty() {
            continue;
        }
        let entry = AgentEntry {
            id: if a.id.is_empty() {
                a.name.clone()
            } else {
                a.id.clone()
            },
            name: a.name.clone(),
            address: "127.0.0.1".into(),
            port: a.port,
            fingerprint: a.fingerprint.clone(),
            trusted: false,
        };
        core.upsert_agent(entry.clone()).await;
        found.push(entry);
    }
    found
}

/// Parse `host:port` into a SocketAddr.
pub fn parse_addr(host: &str, port: u16) -> Option<SocketAddr> {
    let s = format!("{host}:{port}");
    s.parse().ok()
}

/// Encode a `MediaFrame` into bytes for a `media/<id>` stream.
pub fn encode_media(frame: &MediaFrame) -> Result<Vec<u8>> {
    let mut buf = Vec::new();
    frame
        .encode(&mut buf)
        .map_err(|e| Error::Protocol(e.to_string()))?;
    Ok(buf)
}

/// Decode a `MediaFrame` from bytes.
pub fn decode_media(bytes: &[u8]) -> Result<MediaFrame> {
    MediaFrame::decode(bytes).map_err(|e| Error::Protocol(e.to_string()))
}

/// Ask an agent to start a capture stream for `stream_id`.
pub async fn start_capture(
    core: &MasterCore,
    conn: &quinn::Connection,
    stream_id: &str,
    mode: &str,
    max_width: u32,
    max_fps: u32,
) -> Result<String> {
    let mut payload = Vec::new();
    payload.extend_from_slice(stream_id.as_bytes());
    payload.push(b'|');
    payload.extend_from_slice(mode.as_bytes());
    payload.push(b'|');
    payload.extend_from_slice(max_width.to_string().as_bytes());
    payload.push(b'|');
    payload.extend_from_slice(max_fps.to_string().as_bytes());
    let env = teasup_protocol::request(module::CAPTURE, action::START, payload);
    let resp = core.request(conn, &env).await?;
    match resp.body {
        Some(teasup_protocol::pb::envelope::Body::Response(r)) => {
            if r.code == 0 {
                Ok(r.message)
            } else {
                Err(Error::Protocol(r.message))
            }
        }
        _ => Err(Error::Protocol("unexpected response".into())),
    }
}

/// Receive one media frame from an agent's uni-stream `media/<id>`.
pub async fn recv_media(conn: &quinn::Connection) -> Result<MediaFrame> {
    let bytes = teasup_transport::recv_media_once(conn, MEDIA_MAX).await?;
    decode_media(&bytes)
}

pub struct Monitor(quinn::Connection);
impl Drop for Monitor {
    fn drop(&mut self) {
        self.0.close(0u32.into(), b"preview stopped");
    }
}
impl Monitor {
    pub async fn next_frame(&self) -> Result<MediaFrame> {
        let f = recv_media(&self.0).await?;
        if f.stream_id != "preview"
            || f.width == 0
            || f.width > 480
            || f.height == 0
            || f.height > 4096
            || f.data.is_empty()
        {
            return Err(Error::Protocol("invalid preview".into()));
        }
        Ok(f)
    }
}
