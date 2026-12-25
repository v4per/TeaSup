//! Master allow-list: `allowed_masters.txt` in the keys dir (one entry per line,
//! `#` comments). An entry is `<hex fingerprint>` (view/control only) or
//! `<hex fingerprint> privileged` (also host modules: terminal, power, ...).
//! When the file is absent, only the pinned master identity from the keys dir is
//! trusted, and it is privileged.

use std::path::Path;

use teasup_common::{Error, Result};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Master {
    pub fingerprint: String,
    pub privileged: bool,
}

/// Load allowed masters. `Err(InvalidInput)` means a file exists but lists
/// nobody (or has a malformed line): fail closed instead of trusting everyone.
pub fn load_allowed(dir: &Path) -> Result<Vec<Master>> {
    let path = dir.join("allowed_masters.txt");
    if !path.exists() {
        return Ok(Vec::new());
    }
    let text = std::fs::read_to_string(&path).map_err(Error::Io)?;
    let mut list = Vec::new();
    for (n, raw) in text.lines().enumerate() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let mut parts = line.split_whitespace();
        let fingerprint = parts.next().unwrap_or("").to_ascii_lowercase();
        let privileged = match parts.next() {
            None => false,
            Some("privileged") if parts.next().is_none() => true,
            Some(other) => {
                return Err(Error::InvalidInput(format!(
                    "allowed_masters.txt:{}: expected 'privileged', got '{other}'",
                    n + 1
                )))
            }
        };
        if fingerprint.is_empty() || !fingerprint.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(Error::InvalidInput(format!(
                "allowed_masters.txt:{}: invalid fingerprint",
                n + 1
            )));
        }
        list.push(Master {
            fingerprint,
            privileged,
        });
    }
    if list.is_empty() {
        return Err(Error::InvalidInput(
            "allowed_masters.txt has no fingerprints".into(),
        ));
    }
    Ok(list)
}

/// Whether `fp` is in the allow-list, or (empty list) equals the pinned master.
pub fn is_allowed(allowed: &[Master], pinned: &str, fp: &str) -> bool {
    let fp = fp.to_ascii_lowercase();
    if allowed.is_empty() {
        fp == pinned.to_ascii_lowercase()
    } else {
        allowed.iter().any(|m| m.fingerprint == fp)
    }
}

/// Whether `fp` may call host-level modules (terminal, usb, firewall, power).
/// The pinned master is privileged; allow-list entries only with `privileged`.
pub fn is_privileged(allowed: &[Master], pinned: &str, fp: &str) -> bool {
    let fp = fp.to_ascii_lowercase();
    if allowed.is_empty() {
        fp == pinned.to_ascii_lowercase()
    } else {
        allowed.iter().any(|m| m.fingerprint == fp && m.privileged)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn masters(spec: &[(&str, bool)]) -> Vec<Master> {
        spec.iter()
            .map(|(fp, privileged)| Master {
                fingerprint: (*fp).into(),
                privileged: *privileged,
            })
            .collect()
    }

    #[test]
    fn empty_list_falls_back_to_pinned() {
        assert!(is_allowed(&[], "AA", "aa"));
        assert!(!is_allowed(&[], "AA", "bb"));
        assert!(is_allowed(&masters(&[("bb", false)]), "AA", "BB"));
        assert!(!is_allowed(&masters(&[("bb", false)]), "AA", "aa"));
    }

    #[test]
    fn privilege_is_explicit_in_the_allow_list() {
        assert!(is_privileged(&[], "AA", "aa"));
        assert!(!is_privileged(&[], "AA", "bb"));
        let list = masters(&[("aa", false), ("bb", true)]);
        assert!(!is_privileged(&list, "zz", "aa"));
        assert!(is_privileged(&list, "zz", "bb"));
        assert!(!is_privileged(&list, "zz", "cc"));
    }

    #[test]
    fn file_with_no_entries_is_an_error() {
        let dir = std::env::temp_dir().join(format!("teasup-allow-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        assert!(load_allowed(&dir).unwrap().is_empty());
        std::fs::write(dir.join("allowed_masters.txt"), "# only comment\n\n").unwrap();
        assert!(load_allowed(&dir).is_err());
        std::fs::write(dir.join("allowed_masters.txt"), "AA # teacher\nbb privileged\n").unwrap();
        assert_eq!(
            load_allowed(&dir).unwrap(),
            vec![
                Master {
                    fingerprint: "aa".into(),
                    privileged: false
                },
                Master {
                    fingerprint: "bb".into(),
                    privileged: true
                }
            ]
        );
        std::fs::write(dir.join("allowed_masters.txt"), "aa admin\n").unwrap();
        assert!(load_allowed(&dir).is_err());
        std::fs::write(dir.join("allowed_masters.txt"), "not-hex\n").unwrap();
        assert!(load_allowed(&dir).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
