//! Wake-on-LAN magic packet and network interface helpers.

use std::net::{Ipv4Addr, UdpSocket};

/// Build the 102-byte Wake-on-LAN magic packet for `mac`.
pub fn magic_packet(mac: [u8; 6]) -> [u8; 102] {
    let mut p = [0u8; 102];
    p[..6].fill(0xFF);
    for rep in 0..16 {
        let off = 6 + rep * 6;
        p[off..off + 6].copy_from_slice(&mac);
    }
    p
}

/// Send a magic packet to the IPv4 broadcast address on UDP port 9.
pub fn send_magic_packet(mac: [u8; 6], broadcast: Ipv4Addr) -> std::io::Result<()> {
    let sock = UdpSocket::bind(("0.0.0.0", 0))?;
    sock.set_broadcast(true)?;
    sock.send_to(&magic_packet(mac), (broadcast, 9))?;
    Ok(())
}

/// A LAN interface usable for Wake-on-LAN broadcast.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct InterfaceInfo {
    pub name: String,
    pub address: Ipv4Addr,
    pub broadcast: Ipv4Addr,
}

/// Enumerate IPv4 interfaces with broadcast addresses.
pub fn list_interfaces() -> Vec<InterfaceInfo> {
    let mut out = Vec::new();
    if let Ok(ifaces) = if_addrs::get_if_addrs() {
        for iface in ifaces {
            if let if_addrs::IfAddr::V4(v4) = iface.addr {
                if v4.ip.is_loopback() {
                    continue;
                }
                let broadcast = v4
                    .broadcast
                    .unwrap_or_else(|| Ipv4Addr::from(u32::from(v4.ip) | !u32::from(v4.netmask)));
                out.push(InterfaceInfo {
                    name: iface.name,
                    address: v4.ip,
                    broadcast,
                });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packet_layout() {
        let mac = [0x02, 0x1A, 0x2B, 0x3C, 0x4D, 0x5E];
        let p = magic_packet(mac);
        assert_eq!(p.len(), 102);
        assert_eq!(&p[..6], &[0xFF; 6]);
        for rep in 0..16 {
            assert_eq!(&p[6 + rep * 6..12 + rep * 6], &mac);
        }
    }
}
