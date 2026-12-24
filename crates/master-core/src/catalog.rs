//! Persistent agent catalog (configurator, T9a): users' PCs keyed by a stable id.
//!
//! Stored in the user profile (`%APPDATA%\TeaSup\agent-catalog.json`), written
//! atomically (temp + replace). Online state and connections are never stored.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use teasup_common::{Error, Result};

use crate::address::{normalize_mac, validate_address};

pub const DEFAULT_PORT: u16 = 11100;

/// One configured computer in the catalog.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CatalogEntry {
    /// Stable id (never changes on rename; used for trust, groups, layout).
    pub id: String,
    /// Display name shown to the teacher.
    pub name: String,
    /// IP address or LAN host name (without a port).
    pub address: String,
    /// Optional MAC address, normalized to `02:1A:2B:3C:4D:5E`.
    #[serde(default)]
    pub mac: Option<String>,
    /// QUIC port (defaults to 11100).
    #[serde(default = "default_port")]
    pub port: u16,
    /// Pinned trust fingerprint (device key), preserved across renames.
    #[serde(default)]
    pub fingerprint: String,
    /// Whether the device key was trusted.
    #[serde(default)]
    pub trusted: bool,
}

pub fn default_port() -> u16 {
    DEFAULT_PORT
}

/// Connection-related settings.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ConnectionSettings {
    /// Auto-discovery enabled.
    #[serde(default = "default_true")]
    pub discovery_enabled: bool,
    /// Connect timeout in milliseconds.
    #[serde(default = "default_timeout")]
    pub connect_timeout_ms: u64,
    /// Wake-on-LAN broadcast interface name (empty => default interface).
    #[serde(default)]
    pub wol_interface: String,
}

fn default_true() -> bool {
    true
}
fn default_timeout() -> u64 {
    3000
}
impl Default for ConnectionSettings {
    fn default() -> Self {
        Self {
            discovery_enabled: true,
            connect_timeout_ms: default_timeout(),
            wol_interface: String::new(),
        }
    }
}

/// Whole catalog document.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct Catalog {
    #[serde(default)]
    pub entries: Vec<CatalogEntry>,
    #[serde(default)]
    pub connection: ConnectionSettings,
}

impl Catalog {
    pub fn find(&self, id: &str) -> Option<&CatalogEntry> {
        self.entries.iter().find(|e| e.id == id)
    }

    pub fn find_by_address(&self, address: &str) -> Option<&CatalogEntry> {
        self.entries
            .iter()
            .find(|e| e.address.eq_ignore_ascii_case(address))
    }
}

/// Default catalog path in the current user profile.
pub fn default_catalog_path() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("TeaSup"));
    base.join("TeaSup").join("agent-catalog.json")
}

/// Validate a user-supplied entry; returns the normalized entry.
pub fn validate_entry(entry: &CatalogEntry) -> std::result::Result<CatalogEntry, String> {
    if entry.name.trim().is_empty() {
        return Err("??????? ???????? ??????????".into());
    }
    let address = validate_address(&entry.address)?;
    let mac = match entry.mac.as_deref().map(str::trim).filter(|m| !m.is_empty()) {
        Some(m) => Some(normalize_mac(m)?),
        None => None,
    };
    let port = if entry.port == 0 { DEFAULT_PORT } else { entry.port };
    if entry.id.trim().is_empty() {
        return Err("?? ?????? ?????????????".into());
    }
    Ok(CatalogEntry {
        id: entry.id.clone(),
        name: entry.name.trim().to_string(),
        address,
        mac,
        port,
        fingerprint: entry.fingerprint.clone(),
        trusted: entry.trusted,
    })
}

/// Load the catalog from disk; missing file => empty catalog.
pub fn load(path: &Path) -> Result<Catalog> {
    match std::fs::read_to_string(path) {
        Ok(text) => serde_json::from_str(&text).map_err(|e| Error::Config(format!("catalog: {e}"))),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Catalog::default()),
        Err(e) => Err(Error::Io(e)),
    }
}

/// Save the catalog atomically (temp file + rename/replace).
pub fn save(path: &Path, catalog: &Catalog) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(Error::Io)?;
    }
    let text = serde_json::to_string_pretty(catalog).map_err(|e| Error::Config(format!("catalog: {e}")))?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, text.as_bytes()).map_err(Error::Io)?;
    atomic_replace(&tmp, path)?;
    Ok(())
}

#[cfg(windows)]
fn atomic_replace(src: &Path, dst: &Path) -> Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows::core::PCWSTR;
    use windows::Win32::Storage::FileSystem::{
        MoveFileExW, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH,
    };
    let w = |p: &Path| -> Vec<u16> { p.as_os_str().encode_wide().chain(std::iter::once(0)).collect() };
    let s = w(src);
    let d = w(dst);
    unsafe {
        MoveFileExW(
            PCWSTR(s.as_ptr()),
            PCWSTR(d.as_ptr()),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        )
        .map_err(|e| Error::Io(std::io::Error::from_raw_os_error(e.code().0)))?;
    }
    Ok(())
}

#[cfg(not(windows))]
fn atomic_replace(src: &Path, dst: &Path) -> Result<()> {
    std::fs::rename(src, dst).map_err(Error::Io)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str, address: &str, mac: Option<&str>) -> CatalogEntry {
        CatalogEntry {
            id: "pc-01".into(),
            name: name.into(),
            address: address.into(),
            mac: mac.map(String::from),
            port: 11100,
            fingerprint: String::new(),
            trusted: false,
        }
    }

    #[test]
    fn validates_and_normalizes() {
        let e = validate_entry(&entry("????? 01", "192.168.1.21", Some("02:1a:2b:3c:4d:5e"))).unwrap();
        assert_eq!(e.address, "192.168.1.21");
        assert_eq!(e.mac.as_deref(), Some("02:1A:2B:3C:4D:5E"));
        assert!(validate_entry(&entry("", "192.168.1.21", None)).is_err());
        assert!(validate_entry(&entry("x", "PC-01:11100", None)).is_err());
        assert!(validate_entry(&entry("x", "PC-01", Some("zz"))).is_err());
        let no_mac = validate_entry(&entry("x", "PC-01", Some(""))).unwrap();
        assert!(no_mac.mac.is_none());
    }

    #[test]
    fn save_and_load_roundtrip() {
        let dir = std::env::temp_dir().join(format!("teasup-cat-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("agent-catalog.json");
        let mut c = Catalog::default();
        c.entries
            .push(validate_entry(&entry("????? 01", "PC-01", None)).unwrap());
        save(&path, &c).unwrap();
        let loaded = load(&path).unwrap();
        assert_eq!(loaded, c);
        assert!(load(&dir.join("missing.json")).unwrap().entries.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
