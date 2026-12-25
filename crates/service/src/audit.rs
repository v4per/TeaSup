//! Append-only audit log for privileged actions (`<keys-dir>/audit.log`).

use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use sha2::{Digest, Sha256};

#[derive(Clone)]
pub struct Audit {
    path: PathBuf,
}

impl Audit {
    pub fn new(keys_dir: &Path) -> Self {
        Self {
            path: keys_dir.join("audit.log"),
        }
    }

    /// Record one privileged action; failures are logged, never fatal.
    pub fn record(&self, master: &str, action: &str, detail: &str) {
        let secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let line = format!("{secs} {master} {action} {detail}\n");
        match std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
            .and_then(|mut f| f.write_all(line.as_bytes()))
        {
            Ok(()) => {}
            Err(e) => tracing::warn!("audit log: {e}"),
        }
    }
}

/// Hex SHA-256 of a script/command for the audit trail.
pub fn hash_script(script: &str) -> String {
    let digest = Sha256::digest(script.as_bytes());
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audit_appends_and_hashes() {
        let dir = std::env::temp_dir().join(format!("teasup-audit-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let audit = Audit::new(&dir);
        audit.record("fp", "terminal.exec", "shell=cmd exit=0");
        audit.record("fp", "terminal.open", "shell=powershell");
        let text = std::fs::read_to_string(dir.join("audit.log")).unwrap();
        assert_eq!(text.lines().count(), 2);
        assert!(text
            .lines()
            .next()
            .unwrap()
            .contains("terminal.exec shell=cmd exit=0"));
        assert_eq!(hash_script("echo hi").len(), 64);
        assert_ne!(hash_script("echo hi"), hash_script("echo hi2"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
