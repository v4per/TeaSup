#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::sync::Arc;

use tauri::State;
use tokio::sync::Mutex;

use teasup_master_core::{AgentEntry, MasterCore, PingResult};

struct AppState {
    core: Arc<MasterCore>,
    fingerprint: String,
    previews: Mutex<std::collections::HashMap<String, tokio::sync::oneshot::Sender<()>>>,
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
    state
        .core
        .upsert_agent(AgentEntry {
            id,
            name,
            address,
            port,
            fingerprint,
            trusted: false,
        })
        .await;
    Ok(())
}

#[tauri::command]
async fn ping_agent(
    state: State<'_, AppState>,
    id: String,
    address: String,
    port: u16,
) -> Result<PingResult, String> {
    let core = state.core.clone();
    let addr = teasup_master_core::parse_addr(&address, port).ok_or("invalid address")?;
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
    // The master identity is immutable; read it without async.
    state.fingerprint.clone()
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
    let agent = state
        .core
        .list_agents()
        .await
        .into_iter()
        .find(|a| a.id == id)
        .ok_or("unknown agent")?;
    let addr = teasup_master_core::parse_addr(&agent.address, agent.port).ok_or("invalid address")?;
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

fn main() {
    let keys_dir = std::env::var("TEASUP_MASTER_KEYS")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| std::path::PathBuf::from("dev-keys"));
    let core = MasterCore::new(keys_dir).expect("init master core");
    let state = AppState {
        fingerprint: core.fingerprint(),
        core: Arc::new(core),
        previews: Mutex::default(),
    };

    tauri::Builder::default()
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            monitor,
            stop_monitor,
            list_agents,
            add_agent,
            ping_agent,
            discover,
            master_fingerprint
        ])
        .run(tauri::generate_context!())
        .expect("error while running TeaSup Master");
}
