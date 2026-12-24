//! Resolve an agent address (IP literal or LAN host name) to a QUIC endpoint.
//!
//! DNS/hostname resolution is done on every new connection so an address change
//! (DHCP) is picked up and the old connection is dropped.

use std::net::SocketAddr;

use teasup_common::{Error, Result};

/// Resolve `address` (IP or host name) with the standard QUIC port.
pub async fn resolve_endpoint(address: &str, port: u16) -> Result<SocketAddr> {
    let normalized = crate::address::validate_address(address).map_err(Error::InvalidInput)?;
    let target = format!("{normalized}:{port}");
    match tokio::net::lookup_host(target).await {
        Ok(mut it) => it
            .next()
            .ok_or_else(|| Error::Transport(format!("????? ?? ????????: {address}"))),
        Err(e) => Err(Error::Transport(format!("?? ??????? ????????? {address}: {e}"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn resolves_ipv4_literal() {
        let a = resolve_endpoint("127.0.0.1", 11100).await.unwrap();
        assert_eq!(a.port(), 11100);
        assert!(a.ip().is_loopback());
    }

    #[tokio::test]
    async fn resolves_localhost_name() {
        let a = resolve_endpoint("localhost", 11100).await.unwrap();
        assert_eq!(a.port(), 11100);
    }

    #[tokio::test]
    async fn invalid_name_fails() {
        assert!(resolve_endpoint("bad host name", 11100).await.is_err());
        assert!(resolve_endpoint("http://host", 11100).await.is_err());
    }
}
