//! LAN discovery: mDNS (`_teasup._udp.local.`) with a UDP broadcast fallback.

use serde::{Deserialize, Serialize};
use std::net::{Ipv4Addr, SocketAddr, UdpSocket};

pub const SERVICE_TYPE: &str = "_teasup._udp.local.";
pub const BROADCAST_PORT: u16 = 11300;
pub const BROADCAST_MAGIC: &[u8] = b"TEASUP?";

/// Discovery announcement payload.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AgentAnnouncement {
    pub id: String,
    pub name: String,
    pub port: u16,
    pub fingerprint: String,
    pub version: String,
    /// Advertised/observed IPv4 or IPv6 address (filled by the receiver).
    #[serde(default)]
    pub address: String,
}

impl AgentAnnouncement {
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
    pub fn from_json(s: &str) -> Option<Self> {
        serde_json::from_str(s).ok()
    }
}

/// IPv4 broadcast address (best effort; /24-style LAN common in classrooms).
pub fn default_broadcast_addr() -> Ipv4Addr {
    Ipv4Addr::new(255, 255, 255, 255)
}

/// Start a UDP broadcast responder: answers `TEASUP?` with the announcement JSON.
pub fn start_broadcast_responder(announcement: AgentAnnouncement) -> std::io::Result<UdpSocket> {
    let sock = UdpSocket::bind(("0.0.0.0", BROADCAST_PORT))?;
    sock.set_broadcast(true)?;
    let payload = announcement.to_json();
    std::thread::spawn(move || {
        let mut buf = [0u8; 256];
        while let Ok((n, src)) = sock.recv_from(&mut buf) {
            if buf[..n].starts_with(BROADCAST_MAGIC) {
                let _ = sock.send_to(payload.as_bytes(), src);
            }
        }
    });
    UdpSocket::bind(("0.0.0.0", 0))
}

/// Broadcast a discovery request and collect announcements for `timeout`.
pub fn discover_broadcast(timeout: std::time::Duration) -> Vec<AgentAnnouncement> {
    let sock = match UdpSocket::bind(("0.0.0.0", 0)) {
        Ok(s) => s,
        Err(_) => return Vec::new(),
    };
    let _ = sock.set_broadcast(true);
    let _ = sock.set_read_timeout(Some(std::time::Duration::from_millis(200)));
    let target = SocketAddr::from((default_broadcast_addr(), BROADCAST_PORT));
    let _ = sock.send_to(BROADCAST_MAGIC, target);

    let deadline = std::time::Instant::now() + timeout;
    let mut out = Vec::new();
    let mut buf = [0u8; 2048];
    while std::time::Instant::now() < deadline {
        if let Ok((n, src)) = sock.recv_from(&mut buf) {
            if let Some(mut a) = AgentAnnouncement::from_json(&String::from_utf8_lossy(&buf[..n])) {
                if a.address.is_empty() {
                    a.address = src.ip().to_string();
                }
                if !out.contains(&a) {
                    out.push(a);
                }
            }
        }
    }
    out
}

/// Minimal mDNS advertise + browse helpers using mdns-sd.
pub mod mdns {
    use super::*;
    pub use mdns_sd::ServiceDaemon;
    use mdns_sd::{ServiceEvent, ServiceInfo};
    use std::time::Duration;

    /// Advertise this agent's service on the local network.
    pub fn register(ann: &AgentAnnouncement) -> Result<ServiceDaemon, Box<dyn std::error::Error>> {
        let daemon = ServiceDaemon::new()?;
        let host = format!("{}.local.", ann.name.replace('.', "-"));
        let props = [
            ("id", ann.id.as_str()),
            ("fp", ann.fingerprint.as_str()),
            ("ver", ann.version.as_str()),
        ];
        let info =
            ServiceInfo::new(SERVICE_TYPE, &ann.name, &host, (), ann.port, &props[..])?.enable_addr_auto();
        daemon.register(info)?;
        Ok(daemon)
    }

    /// Browse for agents for `timeout`, returning announcements.
    pub fn browse(timeout: Duration) -> Vec<AgentAnnouncement> {
        let daemon = match ServiceDaemon::new() {
            Ok(d) => d,
            Err(_) => return Vec::new(),
        };
        let receiver = match daemon.browse(SERVICE_TYPE) {
            Ok(r) => r,
            Err(_) => return Vec::new(),
        };
        let deadline = std::time::Instant::now() + timeout;
        let mut out = Vec::new();
        while std::time::Instant::now() < deadline {
            let remaining = deadline.saturating_duration_since(std::time::Instant::now());
            match receiver.recv_timeout(remaining) {
                Ok(ServiceEvent::ServiceResolved(resolved)) => {
                    let fp = resolved
                        .get_property_val_str("fp")
                        .unwrap_or_default()
                        .to_string();
                    let id = resolved
                        .get_property_val_str("id")
                        .unwrap_or_default()
                        .to_string();
                    let ver = resolved
                        .get_property_val_str("ver")
                        .unwrap_or_default()
                        .to_string();
                    let port = resolved.get_port();
                    let address = resolved
                        .get_addresses_v4()
                        .into_iter()
                        .next()
                        .map(|a| a.to_string())
                        .unwrap_or_default();
                    let ann = AgentAnnouncement {
                        id,
                        name: resolved.get_hostname().trim_end_matches('.').to_string(),
                        port,
                        fingerprint: fp,
                        version: ver,
                        address,
                    };
                    if !out.contains(&ann) {
                        out.push(ann);
                    }
                }
                Ok(_) => {}
                Err(_) => break,
            }
        }
        out
    }
}
