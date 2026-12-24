//! Validation/normalization for agent addresses and MAC addresses (T9a/T9b).

use std::net::IpAddr;

/// Validate an agent address: IPv4, IPv6 (no brackets) or a LAN host name.
/// Rejects empty input, URLs and `host:port` forms.
pub fn validate_address(input: &str) -> Result<String, String> {
    let s = input.trim();
    if s.is_empty() {
        return Err("????? ?? ??????".into());
    }
    if s.contains("://") {
        return Err("??????? IP-????? ??? ??? ??????????, ? ?? URL".into());
    }
    if s.contains('[') || s.contains(']') {
        return Err("??????? IPv6-????? ??? ?????????? ??????".into());
    }
    // IP literal first (IPv6 contains ':' but is valid).
    if let Ok(ip) = s.parse::<IpAddr>() {
        return Ok(ip.to_string());
    }
    // `host:port` is rejected; a bare host name must not contain ':'.
    if s.contains(':') {
        return Err("???? ????????? ?? ????? ? ???????????? 11100".into());
    }
    // Hostname: letters, digits, hyphen, dot; no leading/trailing hyphen in labels.
    if s.len() > 253
        || !s
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.')
    {
        return Err("???????????? ????? ??? ??? ??????????".into());
    }
    if s.starts_with('.') || s.ends_with('.') || s.contains("..") {
        return Err("???????????? ??? ??????????".into());
    }
    Ok(s.to_string())
}

/// Normalize a MAC address to `02:1A:2B:3C:4D:5E`. Accepts 12 hex digits, or
/// six pairs separated by `:` or `-`. Rejects zero, multicast and broadcast MACs.
pub fn normalize_mac(input: &str) -> Result<String, String> {
    let s = input.trim();
    if s.is_empty() {
        return Err("MAC-????? ?? ??????".into());
    }
    let hex: String = s.chars().filter(|c| *c != ':' && *c != '-').collect();
    let separators_ok = {
        let has_sep = s.contains(':') || s.contains('-');
        if !has_sep {
            hex.len() == 12
        } else {
            let parts: Vec<&str> = s.split([':', '-']).collect();
            parts.len() == 6 && parts.iter().all(|p| p.len() == 2)
        }
    };
    if !separators_ok || hex.len() != 12 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err("???????????? MAC-????? (????? 12 ????????????????? ????)".into());
    }
    let mut bytes = [0u8; 6];
    for i in 0..6 {
        bytes[i] = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16)
            .map_err(|_| "???????????? MAC-?????".to_string())?;
    }
    if bytes == [0u8; 6] {
        return Err("??????? MAC-????? ??????????".into());
    }
    if bytes == [0xFF; 6] {
        return Err("????????????????? MAC-????? ??????????".into());
    }
    if bytes[0] & 1 != 0 {
        return Err("????????? (multicast) MAC-????? ??????????".into());
    }
    Ok(bytes
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(":"))
}

/// Parse a normalized MAC string back into 6 bytes.
pub fn mac_bytes(mac: &str) -> Option<[u8; 6]> {
    let hex: String = mac.chars().filter(|c| c.is_ascii_hexdigit()).collect();
    if hex.len() != 12 {
        return None;
    }
    let mut out = [0u8; 6];
    for i in 0..6 {
        out[i] = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses() {
        assert_eq!(validate_address("192.168.1.21").unwrap(), "192.168.1.21");
        assert_eq!(validate_address("fd00::21").unwrap(), "fd00::21");
        assert_eq!(validate_address(" PC-01 ").unwrap(), "PC-01");
        assert_eq!(validate_address("pc-01.school.lan").unwrap(), "pc-01.school.lan");
        assert!(validate_address("").is_err());
        assert!(validate_address("http://PC-01").is_err());
        assert!(validate_address("PC-01:11100").is_err());
        assert!(validate_address("[fd00::21]").is_err());
        assert!(validate_address("bad host").is_err());
    }

    #[test]
    fn macs() {
        assert_eq!(normalize_mac("021a2b3c4d5e").unwrap(), "02:1A:2B:3C:4D:5E");
        assert_eq!(normalize_mac("02:1a:2b:3c:4d:5e").unwrap(), "02:1A:2B:3C:4D:5E");
        assert_eq!(normalize_mac("02-1A-2B-3C-4D-5E").unwrap(), "02:1A:2B:3C:4D:5E");
        assert!(normalize_mac("00:00:00:00:00:00").is_err());
        assert!(normalize_mac("ff:ff:ff:ff:ff:ff").is_err());
        assert!(normalize_mac("01:00:5e:00:00:01").is_err()); // multicast
        assert!(normalize_mac("02:1a:2b").is_err());
        assert!(normalize_mac("zz:1a:2b:3c:4d:5e").is_err());
    }
}
