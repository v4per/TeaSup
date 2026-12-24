#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::sync::Arc;

use tauri::{Manager, State};
use tokio::sync::Mutex;

use teasup_master_core::{
    AgentEntry, Catalog, ConnectionSettings, ControlInput, InterfaceInfo, MasterCore, PingResult, WolResult,
};

struct ControlSlot {
    conn: quinn::Connection,
    stop: tokio::sync::oneshot::Sender<()>,
}

struct AppState {
    core: Arc<MasterCore>,
    fingerprint: String,
    previews: Mutex<std::collections::HashMap<String, tokio::sync::oneshot::Sender<()>>>,
    controls: Mutex<std::collections::HashMap<String, ControlSlot>>,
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
