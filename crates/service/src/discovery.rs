//! LAN discovery responder: answers UDP broadcast `TEASUP?` and advertises
//! mDNS `_teasup._udp.local` with the service id, port and fingerprint.

use teasup_discovery::AgentAnnouncement;

/// Announcement for this host. `id` is stable per machine (hostname + fingerprint
/// prefix); `address` stays empty so each receiver fills in the real source IP
/// (UDP) or mDNS IPv4 of the interface that reaches it.
pub fn announcement(fingerprint: &str, port: u16) -> AgentAnnouncement {
    let name = std::env::var("COMPUTERNAME").unwrap_or_else(|_| "teasup".into());
    AgentAnnouncement {
        id: format!("{name}-{}", &fingerprint[..fingerprint.len().min(8)]),
        name,
        port,
        fingerprint: fingerprint.to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        address: String::new(),
    }
}

/// Start the UDP broadcast responder and mDNS registration; returns the mDNS
/// daemon so the registration lives as long as the caller keeps it.
pub fn start(ann: &AgentAnnouncement) -> Result<Option<teasup_discovery::mdns::ServiceDaemon>, String> {
    // The broadcast responder owns its socket on a background thread.
    let sock = teasup_discovery::start_broadcast_responder(ann.clone())
        .map_err(|e| format!("discovery broadcast: {e}"))?;
    std::mem::forget(sock);
    match teasup_discovery::mdns::register(ann) {
        Ok(d) => Ok(Some(d)),
        Err(e) => {
            tracing::warn!("discovery mdns: {e}");
            Ok(None)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn announcement_has_stable_id_and_reported_port() {
        let a = announcement("0123456789abcdef", 11100);
        assert_eq!(a.port, 11100);
        assert_eq!(a.fingerprint, "0123456789abcdef");
        assert_eq!(a.address, "");
        assert!(a.id.starts_with(&a.name));
        assert!(a.id.ends_with("-01234567"));
        assert!(!a.version.is_empty());
    }
}
