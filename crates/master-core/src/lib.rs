//! Master core: agent catalog, connection pool and typed commands to agents.
//!
//! Trust boundary: the webview only reaches the network through the narrow
//! Tauri commands in the `teasup-master` crate; all crypto lives here.

pub mod address;
pub mod catalog;
pub mod resolve;
pub mod wol;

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
use teasup_protocol::{
    action, module, Envelope, MediaFrame, NetworkDomain, TerminalData, TerminalExec, TerminalExecResult,
    TerminalFrame, TerminalOpen, TerminalResize, TrafficHistory, TrafficReport, TrafficWatch,
};
use teasup_transport::{client_endpoint, connect, framing};

pub use address::{mac_bytes, normalize_mac, validate_address};
pub use catalog::{
    default_catalog_path, default_port, load as load_catalog, save as save_catalog, validate_entry, Catalog,
    CatalogEntry, ConnectionSettings,
};
pub use resolve::resolve_endpoint;
pub use wol::{list_interfaces, magic_packet, send_magic_packet, InterfaceInfo};

/// An agent known to the master (persisted by device_id).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AgentEntry {
    pub id: String,
    pub name: String,
    pub address: String,
    pub port: u16,
    pub fingerprint: String,
    pub trusted: bool,
    /// Optional MAC for Wake-on-LAN.
    #[serde(default)]
    pub mac: Option<String>,
}

impl From<CatalogEntry> for AgentEntry {
    fn from(c: CatalogEntry) -> Self {
        Self {
            id: c.id,
            name: c.name,
            address: c.address,
            port: c.port,
            fingerprint: c.fingerprint,
            trusted: c.trusted,
            mac: c.mac,
        }
    }
}

impl From<AgentEntry> for CatalogEntry {
    fn from(a: AgentEntry) -> Self {
        Self {
            id: a.id,
            name: a.name,
            address: a.address,
            mac: a.mac,
            port: a.port,
            fingerprint: a.fingerprint,
            trusted: a.trusted,
        }
    }
}

/// Result of a `ping` probe.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PingResult {
    pub ok: bool,
    pub message: String,
}

/// Result of a Wake-on-LAN send for one computer.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WolResult {
    pub id: String,
    pub status: String,
}

/// Send one request envelope over a fresh bi-stream and await its response.
pub async fn send_request(conn: &quinn::Connection, env: &Envelope) -> Result<Envelope> {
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

/// Remote-control input event sent from the webview to an active control stream.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ControlInput {
    /// Normalized absolute pointer position (0..=65535 across the captured frame).
    MouseMove {
        x: u16,
        y: u16,
    },
    /// `button`: 1 = left, 2 = right, 3 = middle.
    MouseButton {
        button: u8,
        down: bool,
    },
    Wheel {
        delta: i16,
    },
    /// Hardware (set 1) keyboard scancode.
    Key {
        scancode: u16,
        extended: bool,
        down: bool,
    },
}

impl ControlInput {
    pub fn to_proto(&self) -> teasup_protocol::InputEvent {
        use teasup_protocol::pb::{input_event::Event, Key, MouseButton, MouseMove, Wheel};
        let event = match *self {
            ControlInput::MouseMove { x, y } => Event::MouseMove(MouseMove {
                x: x.into(),
                y: y.into(),
            }),
            ControlInput::MouseButton { button, down } => Event::MouseButton(MouseButton {
                button: button.into(),
                down,
            }),
            ControlInput::Wheel { delta } => Event::Wheel(Wheel { delta: delta.into() }),
            ControlInput::Key {
                scancode,
                extended,
                down,
            } => Event::Key(Key {
                scancode: scancode.into(),
                extended,
                down,
            }),
        };
        teasup_protocol::InputEvent { event: Some(event) }
    }
}

/// Send one request and return the response payload; non-zero code is an error.
pub async fn command(
    conn: &quinn::Connection,
    module: &str,
    action: &str,
    payload: Vec<u8>,
) -> Result<Vec<u8>> {
    let env = teasup_protocol::request(module, action, payload);
    let resp = send_request(conn, &env).await?;
    match resp.body {
        Some(teasup_protocol::pb::envelope::Body::Response(r)) if r.code == 0 => Ok(r.payload),
        Some(teasup_protocol::pb::envelope::Body::Response(r)) => Err(Error::Protocol(r.message)),
        _ => Err(Error::Protocol("unexpected response".into())),
    }
}

/// Send one local file to the signed-in user's Documents on an agent.
pub async fn distribute_file(conn: &quinn::Connection, path: &std::path::Path) -> Result<()> {
    use sha2::{Digest, Sha256};
    use teasup_protocol::{
        pb::{envelope, file_frame::Kind},
        FileBegin, FileChunk, FileEnd, FileFrame,
    };
    use tokio::io::AsyncReadExt;
    let mut file = tokio::fs::File::open(path).await.map_err(Error::Io)?;
    let metadata = file.metadata().await.map_err(Error::Io)?;
    if !metadata.is_file() || metadata.len() > 256 * 1024 * 1024 {
        return Err(Error::InvalidInput(
            "expected a regular file no larger than 256 MiB".into(),
        ));
    }
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| Error::InvalidInput("invalid file name".into()))?;
    teasup_protocol::file_transfer::validate_relative_path(name)
        .map_err(|e| Error::InvalidInput(e.to_string()))?;
    let env = teasup_protocol::request(module::FILES, "distribute", vec![]);
    let (mut send, mut recv) = conn
        .open_bi()
        .await
        .map_err(|e| Error::Transport(e.to_string()))?;
    framing::write_frame(&mut send, &env.encode_to_vec(), CONTROL_MAX).await?;
    let initial = framing::read_frame(&mut recv, CONTROL_MAX).await?;
    let initial = Envelope::decode(initial.as_slice()).map_err(|e| Error::Protocol(e.to_string()))?;
    if initial.request_id != env.request_id {
        return Err(Error::Protocol("file response mismatch".into()));
    }
    match initial.body {
        Some(envelope::Body::Response(r)) if r.code == 0 => {}
        Some(envelope::Body::Response(r)) => return Err(Error::Protocol(r.message)),
        _ => return Err(Error::Protocol("invalid file response".into())),
    }
    async fn transmit(
        send: &mut quinn::SendStream,
        recv: &mut quinn::RecvStream,
        seq: u64,
        kind: Kind,
    ) -> Result<()> {
        teasup_transport::file_transfer::send(send, &FileFrame { kind: Some(kind) }).await?;
        let reply = framing::read_frame(recv, CONTROL_MAX).await?;
        let reply = Envelope::decode(reply.as_slice()).map_err(|e| Error::Protocol(e.to_string()))?;
        if reply.request_id != seq.to_string() {
            return Err(Error::Protocol("file acknowledgement mismatch".into()));
        }
        match reply.body {
            Some(envelope::Body::Response(r)) if r.code == 0 => Ok(()),
            Some(envelope::Body::Response(r)) => Err(Error::Protocol(r.message)),
            _ => Err(Error::Protocol("invalid file acknowledgement".into())),
        }
    }
    let mut seq = 1u64;
    transmit(
        &mut send,
        &mut recv,
        seq,
        Kind::Begin(FileBegin {
            transfer_id: uuid::Uuid::new_v4().to_string(),
            relative_path: name.to_owned(),
            size: metadata.len(),
        }),
    )
    .await?;
    let mut buf = vec![0u8; 64 * 1024];
    let mut offset = 0u64;
    let mut hash = Sha256::new();
    loop {
        let count = file.read(&mut buf).await.map_err(Error::Io)?;
        if count == 0 {
            break;
        }
        if offset + count as u64 > metadata.len() {
            return Err(Error::InvalidInput("source file changed during transfer".into()));
        }
        hash.update(&buf[..count]);
        seq += 1;
        transmit(
            &mut send,
            &mut recv,
            seq,
            Kind::Chunk(FileChunk {
                offset,
                data: buf[..count].to_vec(),
            }),
        )
        .await?;
        offset += count as u64;
    }
    if offset != metadata.len() {
        return Err(Error::InvalidInput("source file changed during transfer".into()));
    }
    seq += 1;
    transmit(
        &mut send,
        &mut recv,
        seq,
        Kind::End(FileEnd {
            sha256: format!("{:x}", hash.finalize()),
        }),
    )
    .await?;
    send.finish().map_err(|e| Error::Transport(e.to_string()))?;
    Ok(())
}

/// Send one `input.inject` request over an active control connection.
pub async fn send_input(conn: &quinn::Connection, event: ControlInput) -> Result<()> {
    let mut payload = Vec::new();
    event
        .to_proto()
        .encode(&mut payload)
        .map_err(|e| Error::Protocol(e.to_string()))?;
    command(conn, module::INPUT, action::INJECT, payload).await?;
    Ok(())
}

/// Lock physical input (`TRANSPARENT` or `OPAQUE`) and return the lock state.
pub async fn lock_input(conn: &quinn::Connection, mode: teasup_protocol::LockMode) -> Result<String> {
    let payload = command(
        conn,
        module::INPUT,
        action::LOCK,
        mode.as_str().as_bytes().to_vec(),
    )
    .await?;
    Ok(String::from_utf8_lossy(&payload).into_owned())
}

/// Release the input lock and return the lock state.
pub async fn unlock_input(conn: &quinn::Connection) -> Result<String> {
    let payload = command(conn, module::INPUT, action::UNLOCK, Vec::new()).await?;
    Ok(String::from_utf8_lossy(&payload).into_owned())
}

/// Query the lock state (`unlocked` or `locked:<MODE>[:pending]`).
pub async fn input_lock_state(conn: &quinn::Connection) -> Result<String> {
    let payload = command(conn, module::INPUT, action::STATE, Vec::new()).await?;
    Ok(String::from_utf8_lossy(&payload).into_owned())
}

/// Request a traffic snapshot from an agent; `top_n` overrides the row cut-off.
pub async fn traffic_snapshot(conn: &quinn::Connection, top_n: Option<u32>) -> Result<TrafficReport> {
    let payload = match top_n {
        Some(top_n) => TrafficWatch {
            interval_ms: 0,
            top_n,
        }
        .encode_to_vec(),
        None => Vec::new(),
    };
    let bytes = command(conn, module::TRAFFIC, action::SNAPSHOT, payload).await?;
    TrafficReport::decode(bytes.as_slice()).map_err(|e| Error::Protocol(format!("traffic report: {e}")))
}

/// Reset the agent's traffic counters/history and return a fresh report.
pub async fn traffic_clear(conn: &quinn::Connection) -> Result<TrafficReport> {
    let bytes = command(conn, module::TRAFFIC, action::CLEAR, Vec::new()).await?;
    TrafficReport::decode(bytes.as_slice()).map_err(|e| Error::Protocol(format!("traffic report: {e}")))
}

/// Recent traffic reports stored by the agent (oldest first).
pub async fn traffic_history(conn: &quinn::Connection) -> Result<Vec<TrafficReport>> {
    let bytes = command(conn, module::TRAFFIC, action::HISTORY, Vec::new()).await?;
    let history = TrafficHistory::decode(bytes.as_slice())
        .map_err(|e| Error::Protocol(format!("traffic history: {e}")))?;
    Ok(history.reports)
}

/// Add or remove a domain from the agent's block list (`network.block_domain` /
/// `network.unblock_domain`). The service rejects changes while T16 is gated.
pub async fn network_domain(conn: &quinn::Connection, action_name: &str, domain: &str) -> Result<()> {
    if !matches!(action_name, action::BLOCK_DOMAIN | action::UNBLOCK_DOMAIN) {
        return Err(Error::InvalidInput("network domain: bad action".into()));
    }
    let payload = NetworkDomain {
        domain: domain.to_string(),
    }
    .encode_to_vec();
    command(conn, module::NETWORK, action_name, payload).await?;
    Ok(())
}

/// Send one `terminal.*` request that carries a session id in `meta["id"]`.
async fn terminal_request(
    conn: &quinn::Connection,
    action_name: &str,
    id: &str,
    payload: Vec<u8>,
) -> Result<()> {
    let mut env = teasup_protocol::request(module::TERMINAL, action_name, payload);
    env.meta.insert("id".into(), id.to_string());
    let resp = send_request(conn, &env).await?;
    match resp.body {
        Some(teasup_protocol::pb::envelope::Body::Response(r)) if r.code == 0 => Ok(()),
        Some(teasup_protocol::pb::envelope::Body::Response(r)) => Err(Error::Protocol(r.message)),
        _ => Err(Error::Protocol("unexpected response".into())),
    }
}

/// Write bytes into an open terminal session.
pub async fn terminal_write(conn: &quinn::Connection, id: &str, data: &[u8]) -> Result<()> {
    if data.is_empty() || data.len() > 64 * 1024 {
        return Err(Error::InvalidInput("terminal write: bad data size".into()));
    }
    terminal_request(
        conn,
        action::WRITE,
        id,
        TerminalData { data: data.to_vec() }.encode_to_vec(),
    )
    .await
}

/// Resize an open terminal session.
pub async fn terminal_resize(conn: &quinn::Connection, id: &str, cols: u32, rows: u32) -> Result<()> {
    terminal_request(
        conn,
        action::RESIZE,
        id,
        TerminalResize { cols, rows }.encode_to_vec(),
    )
    .await
}

/// Close an open terminal session on the agent.
pub async fn terminal_close(conn: &quinn::Connection, id: &str) -> Result<()> {
    terminal_request(conn, action::CLOSE, id, Vec::new()).await
}

/// One row of a mass `exec` run (rendered as a table in the master UI).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ExecRow {
    pub id: String,
    pub name: String,
    pub ok: bool,
    pub exit_code: i32,
    pub timed_out: bool,
    pub truncated: bool,
    pub stdout: String,
    pub stderr: String,
    /// Transport/host-level failure (the script never ran).
    pub message: String,
}

/// Master state: identities, pinned peer cert, catalog, live connections.
pub struct MasterCore {
    keys_dir: PathBuf,
    master_id: Identity,
    master_tls: TlsIdentity,
    /// Pinned service certificate (DER) the master accepts.
    pinned_service_cert: Option<Vec<u8>>,
    agents: Arc<Mutex<HashMap<String, AgentEntry>>>,
    conns: Arc<Mutex<HashMap<String, quinn::Connection>>>,
    /// Persistent catalog path (user profile).
    catalog_path: PathBuf,
    /// Connection settings (discovery/timeout/WoL interface).
    settings: Arc<Mutex<ConnectionSettings>>,
}

impl MasterCore {
    /// Create from a keys dir containing `master.seed` and `service.seed`/`service.crt`.
    /// Loads the user catalog from `default_catalog_path()`.
    pub fn new(keys_dir: impl Into<PathBuf>) -> Result<Self> {
        Self::with_catalog(keys_dir, default_catalog_path())
    }

    /// Create with an explicit catalog path (used by tests/configurator).
    pub fn with_catalog(keys_dir: impl Into<PathBuf>, catalog_path: impl Into<PathBuf>) -> Result<Self> {
        let keys_dir = keys_dir.into();
        std::fs::create_dir_all(&keys_dir).map_err(Error::Io)?;
        let master_id = store::load_or_create_identity(&keys_dir.join("master.seed").to_string_lossy())?;
        let master_tls = TlsIdentity::from_identity(&master_id)?;

        let cert_path = keys_dir.join("service.crt");
        let pinned_service_cert = if cert_path.exists() {
            Some(std::fs::read(&cert_path).map_err(Error::Io)?)
        } else {
            let sid = store::load_or_create_identity(&keys_dir.join("service.seed").to_string_lossy())?;
            Some(TlsIdentity::from_identity(&sid)?.cert_der)
        };

        let catalog_path = catalog_path.into();
        let catalog = load_catalog(&catalog_path).unwrap_or_default();
        let mut agents = HashMap::new();
        for e in catalog.entries {
            agents.insert(e.id.clone(), AgentEntry::from(e));
        }

        Ok(Self {
            keys_dir,
            master_id,
            master_tls,
            pinned_service_cert,
            agents: Arc::new(Mutex::new(agents)),
            conns: Arc::new(Mutex::new(HashMap::new())),
            catalog_path,
            settings: Arc::new(Mutex::new(catalog.connection)),
        })
    }

    pub fn fingerprint(&self) -> String {
        self.master_id.fingerprint()
    }

    pub fn keys_dir(&self) -> &PathBuf {
        &self.keys_dir
    }

    pub fn catalog_path(&self) -> &PathBuf {
        &self.catalog_path
    }

    /// Connection settings snapshot.
    pub async fn settings(&self) -> ConnectionSettings {
        self.settings.lock().await.clone()
    }

    /// Update connection settings and persist the catalog.
    pub async fn set_settings(&self, settings: ConnectionSettings) -> Result<()> {
        *self.settings.lock().await = settings;
        self.persist_catalog().await
    }

    /// Persist the in-memory agent list + settings to the catalog file.
    pub async fn persist_catalog(&self) -> Result<()> {
        let entries: Vec<CatalogEntry> = {
            let map = self.agents.lock().await;
            let mut v: Vec<CatalogEntry> = map.values().cloned().map(CatalogEntry::from).collect();
            v.sort_by(|a, b| a.name.cmp(&b.name));
            v
        };
        let connection = self.settings.lock().await.clone();
        let catalog = Catalog { entries, connection };
        save_catalog(&self.catalog_path, &catalog)
    }

    /// Replace the whole catalog (configurator "Save"): validates entries, drops
    /// stale connections and persists atomically.
    pub async fn apply_catalog(&self, catalog: Catalog) -> std::result::Result<(), String> {
        let mut validated = Vec::new();
        for e in catalog.entries {
            validated.push(validate_entry(&e)?);
        }
        let mut map = HashMap::new();
        for e in validated {
            map.insert(e.id.clone(), AgentEntry::from(e));
        }
        let mut conns = self.conns.lock().await;
        conns.clear();
        *self.agents.lock().await = map;
        *self.settings.lock().await = catalog.connection;
        self.persist_catalog().await.map_err(|e| e.to_string())
    }

    /// Current catalog document (entries + settings).
    pub async fn catalog(&self) -> Catalog {
        let entries: Vec<CatalogEntry> = {
            let map = self.agents.lock().await;
            let mut v: Vec<CatalogEntry> = map.values().cloned().map(CatalogEntry::from).collect();
            v.sort_by(|a, b| a.name.cmp(&b.name));
            v
        };
        Catalog {
            entries,
            connection: self.settings.lock().await.clone(),
        }
    }

    /// Register or update an agent in the in-memory registry.
    pub async fn upsert_agent(&self, entry: AgentEntry) {
        self.agents.lock().await.insert(entry.id.clone(), entry);
    }

    /// Remove an agent and its connection.
    pub async fn remove_agent(&self, id: &str) {
        self.agents.lock().await.remove(id);
        self.conns.lock().await.remove(id);
    }

    /// List known agents.
    pub async fn list_agents(&self) -> Vec<AgentEntry> {
        let map = self.agents.lock().await;
        let mut v: Vec<_> = map.values().cloned().collect();
        v.sort_by(|a, b| a.name.cmp(&b.name));
        v
    }

    /// Find an agent by id.
    pub async fn get_agent(&self, id: &str) -> Option<AgentEntry> {
        self.agents.lock().await.get(id).cloned()
    }

    /// Resolve an agent address (name/IP) to a socket address using its port.
    pub async fn resolve_agent(entry: &AgentEntry) -> Result<SocketAddr> {
        resolve::resolve_endpoint(&entry.address, entry.port).await
    }

    /// Open (or reuse) a QUIC connection pinned to the service cert.
    ///
    /// Reuses a live connection only for the same resolved address; a changed
    /// address (DHCP) drops the old connection first.
    pub async fn connection(&self, id: &str, addr: SocketAddr) -> Result<quinn::Connection> {
        if let Some(conn) = self.conns.lock().await.get(id) {
            if conn.close_reason().is_none() && conn.remote_address() == addr {
                return Ok(conn.clone());
            }
        }
        let pinned = self
            .pinned_service_cert
            .as_ref()
            .ok_or_else(|| Error::Crypto("no pinned service cert".into()))?;
        let ep = client_endpoint(&self.master_tls, pinned)?;
        let conn = connect(&ep, addr).await?;
        teasup_transport::authenticate(&conn, &self.master_id.fingerprint()).await?;
        self.conns.lock().await.insert(id.to_string(), conn.clone());
        Ok(conn)
    }

    /// Send one request envelope over a fresh bi-stream and await its response.
    pub async fn request(&self, conn: &quinn::Connection, env: &Envelope) -> Result<Envelope> {
        send_request(conn, env).await
    }

    /// Fresh pinned, authenticated connection to `addr` (separate lifetime).
    async fn connect(&self, addr: SocketAddr) -> Result<quinn::Connection> {
        let pin = self
            .pinned_service_cert
            .as_deref()
            .ok_or_else(|| Error::Crypto("missing pin".into()))?;
        let ep = client_endpoint(&self.master_tls, pin)?;
        let conn = connect(&ep, addr).await?;
        teasup_transport::authenticate(&conn, &self.master_id.fingerprint()).await?;
        Ok(conn)
    }

    /// Separate transport lifetime: closing the preview never closes a ping connection.
    pub async fn monitor(&self, addr: SocketAddr) -> Result<Monitor> {
        let conn = self.connect(addr).await?;
        let monitor = Monitor(conn);
        start_capture(self, &monitor.0, "preview", "MONITOR", 480, 3).await?;
        Ok(monitor)
    }

    /// Open a control stream: 1280-wide 15 fps CONTROL frames plus `input.inject`
    /// on the same connection.
    pub async fn control(&self, addr: SocketAddr) -> Result<Control> {
        let conn = self.connect(addr).await?;
        start_capture(self, &conn, "control", "CONTROL", 1280, 15).await?;
        Ok(Control(conn))
    }

    /// Lock or unlock physical input on an agent (no capture stream needed).
    pub async fn set_input_lock(
        &self,
        addr: SocketAddr,
        mode: Option<teasup_protocol::LockMode>,
    ) -> Result<String> {
        let conn = self.connect(addr).await?;
        let result = match mode {
            Some(mode) => lock_input(&conn, mode).await,
            None => unlock_input(&conn).await,
        };
        conn.close(0u32.into(), b"input lock");
        result
    }

    /// Query the agent's input lock state.
    pub async fn input_lock_state(&self, addr: SocketAddr) -> Result<String> {
        let conn = self.connect(addr).await?;
        let result = input_lock_state(&conn).await;
        conn.close(0u32.into(), b"input state");
        result
    }

    /// Open an interactive ConPTY shell on an agent (privileged masters only).
    pub async fn terminal_open(
        &self,
        addr: SocketAddr,
        shell: &str,
        cols: u32,
        rows: u32,
    ) -> Result<TerminalSession> {
        let conn = self.connect(addr).await?;
        let req = TerminalOpen {
            shell: shell.to_string(),
            cols,
            rows,
        };
        let payload = match command(&conn, module::TERMINAL, action::OPEN, req.encode_to_vec()).await {
            Ok(p) => p,
            Err(e) => {
                conn.close(0u32.into(), b"terminal open failed");
                return Err(e);
            }
        };
        let id = String::from_utf8_lossy(&payload).into_owned();
        if id.is_empty() {
            conn.close(0u32.into(), b"terminal open failed");
            return Err(Error::Protocol("terminal.open returned no session id".into()));
        }
        accept_terminal(conn, id).await
    }

    /// Reattach to a shell that survived a dropped connection; the agent replays
    /// the buffered scrollback before resuming live output.
    pub async fn terminal_attach(&self, addr: SocketAddr, session: &str) -> Result<TerminalSession> {
        let conn = self.connect(addr).await?;
        let mut env = teasup_protocol::request(module::TERMINAL, action::ATTACH, Vec::new());
        env.meta.insert("id".into(), session.to_string());
        let payload = match send_request(&conn, &env).await {
            Ok(resp) => match resp.body {
                Some(teasup_protocol::pb::envelope::Body::Response(r)) if r.code == 0 => r.payload,
                Some(teasup_protocol::pb::envelope::Body::Response(r)) => {
                    conn.close(0u32.into(), b"terminal attach failed");
                    return Err(Error::Protocol(r.message));
                }
                _ => {
                    conn.close(0u32.into(), b"terminal attach failed");
                    return Err(Error::Protocol("unexpected response".into()));
                }
            },
            Err(e) => {
                conn.close(0u32.into(), b"terminal attach failed");
                return Err(e);
            }
        };
        let id = if payload.is_empty() {
            session.to_string()
        } else {
            String::from_utf8_lossy(&payload).into_owned()
        };
        accept_terminal(conn, id).await
    }

    /// Run a one-shot script on an agent and collect stdout/stderr/exit code.
    pub async fn terminal_exec(
        &self,
        addr: SocketAddr,
        shell: &str,
        script: &str,
        timeout_sec: u32,
    ) -> Result<teasup_protocol::TerminalExecResult> {
        let conn = self.connect(addr).await?;
        let req = TerminalExec {
            shell: shell.to_string(),
            script: script.to_string(),
            timeout_sec,
        };
        let payload = command(&conn, module::TERMINAL, action::EXEC, req.encode_to_vec()).await;
        conn.close(0u32.into(), b"terminal exec done");
        let payload = payload?;
        TerminalExecResult::decode(payload.as_slice())
            .map_err(|e| Error::Protocol(format!("exec result: {e}")))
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

    /// Ping a catalog agent by id, resolving its address on every call.
    pub async fn ping_agent(&self, id: &str) -> Result<PingResult> {
        let entry = self
            .get_agent(id)
            .await
            .ok_or_else(|| Error::InvalidInput(format!("unknown agent: {id}")))?;
        let addr = Self::resolve_agent(&entry).await?;
        self.ping(id, addr).await
    }

    /// Send a Wake-on-LAN magic packet to an agent identified by its MAC.
    pub async fn wake_agent(&self, id: &str) -> WolResult {
        let entry = match self.get_agent(id).await {
            Some(e) => e,
            None => {
                return WolResult {
                    id: id.to_string(),
                    status: "Пропущен: ПК не найден".into(),
                }
            }
        };
        let Some(mac_str) = entry.mac.as_deref() else {
            return WolResult {
                id: id.to_string(),
                status: "Пропущен: нет MAC".into(),
            };
        };
        let Some(mac) = address::mac_bytes(mac_str) else {
            return WolResult {
                id: id.to_string(),
                status: "Пропущен: нет MAC".into(),
            };
        };
        let settings = self.settings.lock().await.clone();
        let broadcast = select_broadcast(&settings.wol_interface);
        match wol::send_magic_packet(mac, broadcast) {
            Ok(()) => WolResult {
                id: id.to_string(),
                status: "Пакет отправлен".into(),
            },
            Err(e) => WolResult {
                id: id.to_string(),
                status: format!("Ошибка отправки: {e}"),
            },
        }
    }

    /// Wake a group of agents; returns an individual result for each.
    pub async fn wake_group(&self, ids: &[String]) -> Vec<WolResult> {
        let mut out = Vec::new();
        for id in ids {
            out.push(self.wake_agent(id).await);
        }
        out
    }
}

/// Choose the broadcast address: a named interface if configured, else the first LAN one.
pub fn select_broadcast(iface_name: &str) -> std::net::Ipv4Addr {
    let list = list_interfaces();
    if !iface_name.is_empty() {
        if let Some(i) = list.iter().find(|i| i.name == iface_name) {
            return i.broadcast;
        }
    }
    list.first()
        .map(|i| i.broadcast)
        .unwrap_or_else(|| std::net::Ipv4Addr::new(255, 255, 255, 255))
}

/// Discover agents on the LAN (UDP broadcast + mDNS) and upsert them.
///
/// Uses the announced address (not loopback); an entry with a known id is not
/// duplicated, and manual fields (name, MAC, address) are preserved.
pub async fn discover_agents(core: &MasterCore, timeout_ms: u64) -> Vec<AgentEntry> {
    let mut found = Vec::new();
    let dur = std::time::Duration::from_millis(timeout_ms);
    let broadcast = teasup_discovery::discover_broadcast(dur);
    let mdns = teasup_discovery::mdns::browse(dur);
    for a in broadcast.into_iter().chain(mdns) {
        if a.id.is_empty() && a.name.is_empty() {
            continue;
        }
        let id = if a.id.is_empty() {
            a.name.clone()
        } else {
            a.id.clone()
        };
        let address = if a.address.is_empty() {
            "127.0.0.1".to_string()
        } else {
            a.address.clone()
        };
        // Existing entry (by discovery id, or a manually configured PC with the
        // same name/address): keep manual name/address/MAC; fill fingerprint if empty.
        let existing = match core.get_agent(&id).await {
            Some(e) => Some(e),
            None => core
                .list_agents()
                .await
                .into_iter()
                .find(|e| e.name.eq_ignore_ascii_case(&a.name)),
        };
        let entry = match existing {
            Some(mut e) => {
                if e.fingerprint.is_empty() {
                    e.fingerprint = a.fingerprint.clone();
                }
                e
            }
            None => AgentEntry {
                id: id.clone(),
                name: a.name.clone(),
                address,
                port: a.port,
                fingerprint: a.fingerprint.clone(),
                trusted: false,
                mac: None,
            },
        };
        core.upsert_agent(entry.clone()).await;
        found.push(entry);
    }
    found
}

/// Legacy helper: parse `host:port` into a SocketAddr (numeric IP only).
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

/// Full-size remote-control stream (CONTROL profile) with input injection.
pub struct Control(quinn::Connection);
impl Drop for Control {
    fn drop(&mut self) {
        self.0.close(0u32.into(), b"control stopped");
    }
}
impl Control {
    /// Underlying connection for `send_input`.
    pub fn connection(&self) -> &quinn::Connection {
        &self.0
    }

    pub async fn next_frame(&self) -> Result<MediaFrame> {
        let f = recv_media(&self.0).await?;
        if f.stream_id != "control"
            || f.width == 0
            || f.width > 1920
            || f.height == 0
            || f.height > 4096
            || f.data.is_empty()
        {
            return Err(Error::Protocol("invalid control frame".into()));
        }
        Ok(f)
    }

    pub async fn input(&self, event: ControlInput) -> Result<()> {
        send_input(&self.0, event).await
    }

    pub async fn lock(&self, mode: teasup_protocol::LockMode) -> Result<String> {
        lock_input(&self.0, mode).await
    }

    pub async fn unlock(&self) -> Result<String> {
        unlock_input(&self.0).await
    }

    pub async fn lock_state(&self) -> Result<String> {
        input_lock_state(&self.0).await
    }
}

/// Interactive ConPTY session: shell output arrives on a uni-stream opened by
/// the agent before it answers `terminal.open`.
pub struct TerminalSession {
    conn: quinn::Connection,
    id: String,
    recv: quinn::RecvStream,
}

/// Accept the agent's output uni-stream for a freshly opened or reattached shell.
async fn accept_terminal(conn: quinn::Connection, id: String) -> Result<TerminalSession> {
    let recv = match conn.accept_uni().await {
        Ok(r) => r,
        Err(e) => {
            conn.close(0u32.into(), b"terminal output missing");
            return Err(Error::Transport(format!("accept_uni: {e}")));
        }
    };
    Ok(TerminalSession { conn, id, recv })
}

impl TerminalSession {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn connection(&self) -> quinn::Connection {
        self.conn.clone()
    }

    pub async fn write(&self, data: &[u8]) -> Result<()> {
        terminal_write(&self.conn, &self.id, data).await
    }

    pub async fn resize(&self, cols: u32, rows: u32) -> Result<()> {
        terminal_resize(&self.conn, &self.id, cols, rows).await
    }

    /// Next chunk of shell output; the agent ends the stream after `done`.
    pub async fn next_frame(&mut self) -> Result<TerminalFrame> {
        let bytes = framing::read_frame(&mut self.recv, CONTROL_MAX).await?;
        TerminalFrame::decode(bytes.as_slice()).map_err(|e| Error::Protocol(format!("terminal frame: {e}")))
    }

    /// Ask the agent to close the shell and drop the connection.
    pub async fn close(self) -> Result<()> {
        let result = terminal_close(&self.conn, &self.id).await;
        self.conn.close(0u32.into(), b"terminal closed");
        result
    }
}
