#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::sync::Arc;

use tauri::{Manager, State};
use tokio::sync::Mutex;

use teasup_master_core::{
    AgentEntry, Catalog, ConnectionSettings, ControlInput, ExecRow, InterfaceInfo, MasterCore, PingResult,
    WolResult,
};

struct ControlSlot {
    conn: quinn::Connection,
    stop: tokio::sync::oneshot::Sender<()>,
}

struct TerminalSlot {
    conn: quinn::Connection,
    id: String,
    stop: tokio::sync::oneshot::Sender<()>,
}

struct AppState {
    core: Arc<MasterCore>,
    fingerprint: String,
    previews: Mutex<std::collections::HashMap<String, tokio::sync::oneshot::Sender<()>>>,
    controls: Mutex<std::collections::HashMap<String, ControlSlot>>,
    terminals: Mutex<std::collections::HashMap<String, TerminalSlot>>,
}

#[tauri::command]
async fn list_agents(state: State<'_, AppState>) -> Result<Vec<AgentEntry>, String> {
    Ok(state.core.list_agents().await)
}

#[tauri::command]
async fn add_agent(
    state: State<'_, AppState>,
    id: String,
    name: String,
    address: String,
    port: u16,
    fingerprint: String,
) -> Result<(), String> {
    let entry = teasup_master_core::validate_entry(&teasup_master_core::CatalogEntry {
        id,
        name,
        address,
        mac: None,
        port,
        fingerprint,
        trusted: false,
    })?;
    state.core.upsert_agent(AgentEntry::from(entry)).await;
    state.core.persist_catalog().await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn remove_agent(state: State<'_, AppState>, id: String) -> Result<(), String> {
    state.core.remove_agent(&id).await;
    state.core.persist_catalog().await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_catalog(state: State<'_, AppState>) -> Result<Catalog, String> {
    Ok(state.core.catalog().await)
}

#[tauri::command]
async fn apply_catalog(state: State<'_, AppState>, catalog: Catalog) -> Result<(), String> {
    state.core.apply_catalog(catalog).await
}

#[tauri::command]
async fn get_settings(state: State<'_, AppState>) -> Result<ConnectionSettings, String> {
    Ok(state.core.settings().await)
}

#[tauri::command]
async fn set_settings(state: State<'_, AppState>, settings: ConnectionSettings) -> Result<(), String> {
    state.core.set_settings(settings).await.map_err(|e| e.to_string())
}

#[tauri::command]
fn list_interfaces() -> Vec<InterfaceInfo> {
    teasup_master_core::list_interfaces()
}

#[tauri::command]
async fn wake_agents(state: State<'_, AppState>, ids: Vec<String>) -> Result<Vec<WolResult>, String> {
    Ok(state.core.wake_group(&ids).await)
}

#[tauri::command]
async fn ping_agent(
    state: State<'_, AppState>,
    id: String,
    address: String,
    port: Option<u16>,
) -> Result<PingResult, String> {
    let core = state.core.clone();
    let port = port.unwrap_or(teasup_master_core::default_port());
    let addr = if let Some(a) = teasup_master_core::parse_addr(&address, port) {
        a
    } else {
        teasup_master_core::resolve_endpoint(&address, port)
            .await
            .map_err(|e| e.to_string())?
    };
    core.ping(&id, addr).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn discover(state: State<'_, AppState>, timeout_ms: Option<u64>) -> Result<Vec<AgentEntry>, String> {
    let core = state.core.clone();
    let found = teasup_master_core::discover_agents(&core, timeout_ms.unwrap_or(1500)).await;
    Ok(found)
}

#[tauri::command]
fn master_fingerprint(state: State<'_, AppState>) -> String {
    state.fingerprint.clone()
}

#[tauri::command]
fn open_settings(app: tauri::AppHandle) -> Result<(), String> {
    let win = app
        .get_webview_window("settings")
        .ok_or("settings window missing")?;
    win.show().map_err(|e| e.to_string())?;
    let _ = win.set_focus();
    Ok(())
}

#[tauri::command]
async fn stop_monitor(state: State<'_, AppState>, ticket: String) -> Result<(), String> {
    if let Some(tx) = state.previews.lock().await.remove(&ticket) {
        let _ = tx.send(());
    }
    Ok(())
}

#[tauri::command]
async fn monitor(
    state: State<'_, AppState>,
    id: String,
    ticket: String,
    frames: tauri::ipc::Channel<tauri::ipc::Response>,
) -> Result<(), String> {
    let agent = state.core.get_agent(&id).await.ok_or("unknown agent")?;
    let addr = tokio::time::timeout(
        std::time::Duration::from_secs(5),
        MasterCore::resolve_agent(&agent),
    )
    .await
    .map_err(|_| "resolve timeout")?
    .map_err(|e| e.to_string())?;
    let (tx, rx) = tokio::sync::oneshot::channel();
    {
        let mut map = state.previews.lock().await;
        if map.contains_key(&ticket) || map.len() >= 13 {
            return Err("preview limit".into());
        }
        map.insert(ticket.clone(), tx);
    }
    let stream = async {
        let monitor = tokio::time::timeout(std::time::Duration::from_secs(12), state.core.monitor(addr))
            .await
            .map_err(|_| "monitor timeout")?
            .map_err(|e| e.to_string())?;
        let mut last = -1;
        loop {
            let frame = monitor.next_frame().await.map_err(|e| e.to_string())?;
            if frame.pts_us <= last {
                continue;
            }
            last = frame.pts_us;
            let mut packet = Vec::with_capacity(8 + frame.data.len());
            packet.extend_from_slice(&last.to_le_bytes());
            packet.extend_from_slice(&frame.data);
            frames
                .send(tauri::ipc::Response::new(packet))
                .map_err(|e| e.to_string())?;
        }
    };
    let result = tokio::select! {_=rx=>Ok(()),r=stream=>r};
    state.previews.lock().await.remove(&ticket);
    result
}

async fn agent_addr(state: &AppState, id: &str) -> Result<std::net::SocketAddr, String> {
    let agent = state.core.get_agent(id).await.ok_or("unknown agent")?;
    tokio::time::timeout(
        std::time::Duration::from_secs(5),
        MasterCore::resolve_agent(&agent),
    )
    .await
    .map_err(|_| "resolve timeout".to_string())?
    .map_err(|e| e.to_string())
}

#[tauri::command]
async fn input_lock(state: State<'_, AppState>, id: String, mode: Option<String>) -> Result<String, String> {
    let addr = agent_addr(&state, &id).await?;
    let mode = match mode.as_deref() {
        None => None,
        Some("TRANSPARENT") => Some(teasup_protocol::LockMode::Transparent),
        Some("OPAQUE") => Some(teasup_protocol::LockMode::Opaque),
        Some(other) => return Err(format!("unknown lock mode: {other}")),
    };
    tokio::time::timeout(
        std::time::Duration::from_secs(15),
        state.core.set_input_lock(addr, mode),
    )
    .await
    .map_err(|_| "input lock timeout".to_string())?
    .map_err(|e| e.to_string())
}

#[tauri::command]
async fn input_lock_state(state: State<'_, AppState>, id: String) -> Result<String, String> {
    let addr = agent_addr(&state, &id).await?;
    tokio::time::timeout(
        std::time::Duration::from_secs(10),
        state.core.input_lock_state(addr),
    )
    .await
    .map_err(|_| "input state timeout".to_string())?
    .map_err(|e| e.to_string())
}

#[tauri::command]
fn open_control(app: tauri::AppHandle, id: String, name: String) -> Result<(), String> {
    let target = serde_json::json!({ "id": id, "name": name }).to_string();
    if let Some(win) = app.get_webview_window("control") {
        win.eval(format!(
            "window.__teasupSetTarget && window.__teasupSetTarget({target})"
        ))
        .map_err(|e| e.to_string())?;
        win.set_title(&format!("TeaSup — управление: {name}"))
            .map_err(|e| e.to_string())?;
        win.show().map_err(|e| e.to_string())?;
        let _ = win.set_focus();
        return Ok(());
    }
    let script = format!("window.__TEASUP_CONTROL = {target};");
    tauri::WebviewWindowBuilder::new(&app, "control", tauri::WebviewUrl::App("control.html".into()))
        .title(format!("TeaSup — управление: {name}"))
        .inner_size(1120.0, 760.0)
        .initialization_script(&script)
        .build()
        .map_err(|e| e.to_string())?;
    Ok(())
}

async fn run_control(
    state: &AppState,
    ctl: teasup_master_core::Control,
    ticket: &str,
    frames: tauri::ipc::Channel<tauri::ipc::Response>,
    stop: tokio::sync::oneshot::Sender<()>,
) -> Result<(), String> {
    state.controls.lock().await.insert(
        ticket.to_string(),
        ControlSlot {
            conn: ctl.connection().clone(),
            stop,
        },
    );
    let mut last = -1;
    loop {
        let frame = ctl.next_frame().await.map_err(|e| e.to_string())?;
        if frame.pts_us <= last {
            continue;
        }
        last = frame.pts_us;
        let mut packet = Vec::with_capacity(8 + frame.data.len());
        packet.extend_from_slice(&last.to_le_bytes());
        packet.extend_from_slice(&frame.data);
        frames
            .send(tauri::ipc::Response::new(packet))
            .map_err(|e| e.to_string())?;
    }
}

#[tauri::command]
async fn control(
    state: State<'_, AppState>,
    id: String,
    ticket: String,
    frames: tauri::ipc::Channel<tauri::ipc::Response>,
) -> Result<(), String> {
    let agent = state.core.get_agent(&id).await.ok_or("unknown agent")?;
    let addr = tokio::time::timeout(
        std::time::Duration::from_secs(5),
        MasterCore::resolve_agent(&agent),
    )
    .await
    .map_err(|_| "resolve timeout")?
    .map_err(|e| e.to_string())?;
    if state.controls.lock().await.len() >= 4 {
        return Err("control limit".into());
    }
    let (tx, rx) = tokio::sync::oneshot::channel();
    let ctl = tokio::time::timeout(std::time::Duration::from_secs(12), state.core.control(addr))
        .await
        .map_err(|_| "control timeout")?
        .map_err(|e| e.to_string())?;
    let result = tokio::select! {
        _ = rx => Ok(()),
        r = run_control(&state, ctl, &ticket, frames, tx) => r,
    };
    state.controls.lock().await.remove(&ticket);
    result
}

#[tauri::command]
async fn control_input(
    state: State<'_, AppState>,
    ticket: String,
    event: ControlInput,
) -> Result<(), String> {
    let conn = {
        let map = state.controls.lock().await;
        map.get(&ticket).ok_or("control not active")?.conn.clone()
    };
    teasup_master_core::send_input(&conn, event)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn stop_control(state: State<'_, AppState>, ticket: String) -> Result<(), String> {
    if let Some(slot) = state.controls.lock().await.remove(&ticket) {
        let _ = slot.stop.send(());
    }
    Ok(())
}

#[tauri::command]
fn open_terminal(app: tauri::AppHandle, id: String, name: String) -> Result<(), String> {
    let target = serde_json::json!({ "id": id, "name": name }).to_string();
    if let Some(win) = app.get_webview_window("terminal") {
        win.eval(format!(
            "window.__teasupSetTarget && window.__teasupSetTarget({target})"
        ))
        .map_err(|e| e.to_string())?;
        win.set_title(&format!("TeaSup — терминал: {name}"))
            .map_err(|e| e.to_string())?;
        win.show().map_err(|e| e.to_string())?;
        let _ = win.set_focus();
        return Ok(());
    }
    let script = format!("window.__TEASUP_TERMINAL = {target};");
    tauri::WebviewWindowBuilder::new(&app, "terminal", tauri::WebviewUrl::App("terminal.html".into()))
        .title(format!("TeaSup — терминал: {name}"))
        .inner_size(920.0, 620.0)
        .initialization_script(&script)
        .build()
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn terminal_open(
    state: State<'_, AppState>,
    id: String,
    ticket: String,
    shell: String,
    cols: u32,
    rows: u32,
    frames: tauri::ipc::Channel<tauri::ipc::Response>,
) -> Result<(), String> {
    let addr = agent_addr(&state, &id).await?;
    if state.terminals.lock().await.len() >= 4 {
        return Err("terminal limit".into());
    }
    let term = tokio::time::timeout(
        std::time::Duration::from_secs(15),
        state.core.terminal_open(addr, &shell, cols, rows),
    )
    .await
    .map_err(|_| "terminal open timeout".to_string())?
    .map_err(|e| e.to_string())?;
    pump_terminal(&state, ticket, term, frames).await
}

/// Reattach to a shell that survived a dropped connection; the agent replays
/// its scrollback first so the webview rebuilds the screen.
#[tauri::command]
async fn terminal_attach(
    state: State<'_, AppState>,
    id: String,
    ticket: String,
    session: String,
    cols: u32,
    rows: u32,
    frames: tauri::ipc::Channel<tauri::ipc::Response>,
) -> Result<(), String> {
    let addr = agent_addr(&state, &id).await?;
    if state.terminals.lock().await.len() >= 4 {
        return Err("terminal limit".into());
    }
    let term = tokio::time::timeout(
        std::time::Duration::from_secs(15),
        state.core.terminal_attach(addr, &session),
    )
    .await
    .map_err(|_| "terminal attach timeout".to_string())?
    .map_err(|e| e.to_string())?;
    term.resize(cols, rows).await.map_err(|e| e.to_string())?;
    pump_terminal(&state, ticket, term, frames).await
}

/// Register the ticket, stream frames to the webview and clean up when the
/// stream ends or the webview closes the ticket.
async fn pump_terminal(
    state: &AppState,
    ticket: String,
    mut term: teasup_master_core::TerminalSession,
    frames: tauri::ipc::Channel<tauri::ipc::Response>,
) -> Result<(), String> {
    let conn = term.connection();
    let term_id = term.id().to_string();
    let (tx, rx) = tokio::sync::oneshot::channel();
    state.terminals.lock().await.insert(
        ticket.clone(),
        TerminalSlot {
            conn: conn.clone(),
            id: term_id.clone(),
            stop: tx,
        },
    );
    // Packet 2 tells the webview which agent-side session this ticket drives
    // (needed to reattach after a connection loss).
    let mut hello = Vec::with_capacity(1 + term_id.len());
    hello.push(2u8);
    hello.extend_from_slice(term_id.as_bytes());
    frames
        .send(tauri::ipc::Response::new(hello))
        .map_err(|e| e.to_string())?;
    let stream = async {
        loop {
            let frame = term.next_frame().await.map_err(|e| e.to_string())?;
            // Packet: 0 = shell bytes, 1 = exit code (i32 LE).
            let mut packet = Vec::with_capacity(1 + frame.data.len());
            packet.push(if frame.done { 1 } else { 0 });
            if frame.done {
                packet.extend_from_slice(&frame.exit_code.to_le_bytes());
            } else {
                packet.extend_from_slice(&frame.data);
            }
            frames
                .send(tauri::ipc::Response::new(packet))
                .map_err(|e| e.to_string())?;
            if frame.done {
                return Ok(());
            }
        }
    };
    let result: Result<(), String> = tokio::select! {
        _ = rx => {
            let _ = teasup_master_core::terminal_close(&conn, &term_id).await;
            Ok(())
        }
        r = stream => r,
    };
    state.terminals.lock().await.remove(&ticket);
    result
}

async fn terminal_slot(state: &AppState, ticket: &str) -> Result<(quinn::Connection, String), String> {
    let map = state.terminals.lock().await;
    let slot = map.get(ticket).ok_or("terminal not active")?;
    Ok((slot.conn.clone(), slot.id.clone()))
}

#[tauri::command]
async fn terminal_write(state: State<'_, AppState>, ticket: String, data: String) -> Result<(), String> {
    let (conn, id) = terminal_slot(&state, &ticket).await?;
    teasup_master_core::terminal_write(&conn, &id, data.as_bytes())
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn terminal_resize(
    state: State<'_, AppState>,
    ticket: String,
    cols: u32,
    rows: u32,
) -> Result<(), String> {
    let (conn, id) = terminal_slot(&state, &ticket).await?;
    teasup_master_core::terminal_resize(&conn, &id, cols, rows)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn terminal_close(state: State<'_, AppState>, ticket: String) -> Result<(), String> {
    if let Some(slot) = state.terminals.lock().await.remove(&ticket) {
        let _ = slot.stop.send(());
    }
    Ok(())
}

fn exec_failed(id: String, name: String, message: String) -> ExecRow {
    ExecRow {
        id,
        name,
        ok: false,
        exit_code: -1,
        timed_out: false,
        truncated: false,
        stdout: String::new(),
        stderr: String::new(),
        message,
    }
}

#[tauri::command]
async fn exec_agents(
    state: State<'_, AppState>,
    ids: Vec<String>,
    shell: String,
    script: String,
    timeout: Option<u32>,
) -> Result<Vec<ExecRow>, String> {
    let mut set = tokio::task::JoinSet::new();
    for id in ids {
        let core = state.core.clone();
        let shell = shell.clone();
        let script = script.clone();
        let timeout = timeout.unwrap_or(0);
        set.spawn(async move {
            let agent = match core.get_agent(&id).await {
                Some(a) => a,
                None => return exec_failed(id, String::new(), "unknown agent".into()),
            };
            let name = agent.name.clone();
            let addr = match tokio::time::timeout(
                std::time::Duration::from_secs(10),
                MasterCore::resolve_agent(&agent),
            )
            .await
            {
                Ok(Ok(a)) => a,
                Ok(Err(e)) => return exec_failed(id, name, e.to_string()),
                Err(_) => return exec_failed(id, name, "resolve timeout".into()),
            };
            match core.terminal_exec(addr, &shell, &script, timeout).await {
                Ok(r) => ExecRow {
                    id,
                    name,
                    ok: true,
                    exit_code: r.exit_code,
                    timed_out: r.timed_out,
                    truncated: r.truncated,
                    stdout: String::from_utf8_lossy(&r.stdout).into_owned(),
                    stderr: String::from_utf8_lossy(&r.stderr).into_owned(),
                    message: String::new(),
                },
                Err(e) => exec_failed(id, name, e.to_string()),
            }
        });
    }
    let mut rows = Vec::new();
    while let Some(joined) = set.join_next().await {
        match joined {
            Ok(row) => rows.push(row),
            Err(e) => return Err(format!("exec task failed: {e}")),
        }
    }
    rows.sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.id.cmp(&b.id)));
    Ok(rows)
}

#[derive(serde::Serialize)]
struct TrafficAppRow {
    app: String,
    bytes_in: u64,
    bytes_out: u64,
    connections: u32,
}

#[derive(serde::Serialize)]
struct TrafficSiteRow {
    domain: String,
    remote_ip: String,
    bytes_in: u64,
    bytes_out: u64,
    connections: u32,
}

#[derive(serde::Serialize)]
struct TrafficRow {
    id: String,
    name: String,
    ok: bool,
    message: String,
    ts_ms: u64,
    total_in: u64,
    total_out: u64,
    connections: u32,
    apps: Vec<TrafficAppRow>,
    sites: Vec<TrafficSiteRow>,
}

fn traffic_fail(id: String, name: String, message: String) -> TrafficRow {
    TrafficRow {
        id,
        name,
        ok: false,
        message,
        ts_ms: 0,
        total_in: 0,
        total_out: 0,
        connections: 0,
        apps: Vec::new(),
        sites: Vec::new(),
    }
}

fn traffic_row(id: String, name: String, report: teasup_protocol::TrafficReport) -> TrafficRow {
    TrafficRow {
        id,
        name,
        ok: true,
        message: String::new(),
        ts_ms: report.ts_ms,
        total_in: report.total_in,
        total_out: report.total_out,
        connections: report.connections,
        apps: report
            .apps
            .into_iter()
            .map(|a| TrafficAppRow {
                app: a.app,
                bytes_in: a.bytes_in,
                bytes_out: a.bytes_out,
                connections: a.connections,
            })
            .collect(),
        sites: report
            .sites
            .into_iter()
            .map(|s| TrafficSiteRow {
                domain: s.domain,
                remote_ip: s.remote_ip,
                bytes_in: s.bytes_in,
                bytes_out: s.bytes_out,
                connections: s.connections,
            })
            .collect(),
    }
}

async fn traffic_for_agents(
    core: Arc<MasterCore>,
    ids: Vec<String>,
    top_n: Option<u32>,
    clear: bool,
) -> Result<Vec<TrafficRow>, String> {
    let mut set = tokio::task::JoinSet::new();
    for id in ids {
        let core = core.clone();
        set.spawn(async move {
            let Some(agent) = core.get_agent(&id).await else {
                return traffic_fail(id, String::new(), "unknown agent".into());
            };
            let name = agent.name.clone();
            let addr = match tokio::time::timeout(
                std::time::Duration::from_secs(10),
                MasterCore::resolve_agent(&agent),
            )
            .await
            {
                Ok(Ok(a)) => a,
                Ok(Err(e)) => return traffic_fail(id, name, e.to_string()),
                Err(_) => return traffic_fail(id, name, "resolve timeout".into()),
            };
            let conn =
                match tokio::time::timeout(std::time::Duration::from_secs(10), core.connection(&id, addr))
                    .await
                {
                    Ok(Ok(c)) => c,
                    Ok(Err(e)) => return traffic_fail(id, name, e.to_string()),
                    Err(_) => return traffic_fail(id, name, "connect timeout".into()),
                };
            let call = async {
                if clear {
                    teasup_master_core::traffic_clear(&conn).await
                } else {
                    teasup_master_core::traffic_snapshot(&conn, top_n).await
                }
            };
            match tokio::time::timeout(std::time::Duration::from_secs(15), call).await {
                Ok(Ok(report)) => traffic_row(id, name, report),
                Ok(Err(e)) => traffic_fail(id, name, e.to_string()),
                Err(_) => traffic_fail(id, name, "traffic timeout".into()),
            }
        });
    }
    let mut rows = Vec::new();
    while let Some(joined) = set.join_next().await {
        match joined {
            Ok(row) => rows.push(row),
            Err(e) => return Err(format!("traffic task failed: {e}")),
        }
    }
    rows.sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.id.cmp(&b.id)));
    Ok(rows)
}

#[tauri::command]
async fn traffic_snapshot(
    state: State<'_, AppState>,
    ids: Vec<String>,
    top_n: Option<u32>,
) -> Result<Vec<TrafficRow>, String> {
    traffic_for_agents(state.core.clone(), ids, top_n, false).await
}

#[tauri::command]
async fn traffic_clear(state: State<'_, AppState>, ids: Vec<String>) -> Result<Vec<TrafficRow>, String> {
    traffic_for_agents(state.core.clone(), ids, None, true).await
}

#[tauri::command]
async fn distribute_file(state: State<'_, AppState>, id: String, path: String) -> Result<(), String> {
    let agent = state.core.get_agent(&id).await.ok_or("unknown agent")?;
    let addr = tokio::time::timeout(
        std::time::Duration::from_secs(10),
        MasterCore::resolve_agent(&agent),
    )
    .await
    .map_err(|_| "resolve timeout")?
    .map_err(|e| e.to_string())?;
    let conn = tokio::time::timeout(
        std::time::Duration::from_secs(10),
        state.core.connection(&id, addr),
    )
    .await
    .map_err(|_| "connect timeout")?
    .map_err(|e| e.to_string())?;
    tokio::time::timeout(
        std::time::Duration::from_secs(610),
        teasup_master_core::distribute_file(&conn, std::path::Path::new(&path)),
    )
    .await
    .map_err(|_| "file transfer timeout")?
    .map_err(|e| e.to_string())
}

#[tauri::command]
async fn network_domain(
    state: State<'_, AppState>,
    id: String,
    action: String,
    domain: String,
) -> Result<(), String> {
    let agent = state.core.get_agent(&id).await.ok_or("unknown agent")?;
    let addr = tokio::time::timeout(
        std::time::Duration::from_secs(10),
        MasterCore::resolve_agent(&agent),
    )
    .await
    .map_err(|_| "resolve timeout")?
    .map_err(|e| e.to_string())?;
    let conn = tokio::time::timeout(
        std::time::Duration::from_secs(10),
        state.core.connection(&id, addr),
    )
    .await
    .map_err(|_| "connect timeout")?
    .map_err(|e| e.to_string())?;
    teasup_master_core::network_domain(&conn, &action, &domain)
        .await
        .map_err(|e| e.to_string())
}

fn main() {
    let keys_dir = std::env::var("TEASUP_MASTER_KEYS")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| std::path::PathBuf::from("dev-keys"));
    let core = MasterCore::new(keys_dir).expect("init master core");
    let state = AppState {
        fingerprint: core.fingerprint(),
        core: Arc::new(core),
        previews: Mutex::default(),
        controls: Mutex::default(),
        terminals: Mutex::default(),
    };

    tauri::Builder::default()
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            monitor,
            stop_monitor,
            control,
            control_input,
            stop_control,
            input_lock,
            input_lock_state,
            open_control,
            open_terminal,
            terminal_open,
            terminal_attach,
            terminal_write,
            terminal_resize,
            terminal_close,
            exec_agents,
            traffic_snapshot,
            traffic_clear,
            distribute_file,
            network_domain,
            list_agents,
            add_agent,
            remove_agent,
            get_catalog,
            apply_catalog,
            get_settings,
            set_settings,
            list_interfaces,
            wake_agents,
            ping_agent,
            discover,
            master_fingerprint,
            open_settings
        ])
        .run(tauri::generate_context!())
        .expect("error while running TeaSup Master");
}
