//! Master allow-list: `allowed_masters.txt` in the keys dir (one hex fingerprint
//! per line, `#` comments). When the file is absent, only the pinned master
//! identity from the keys dir is trusted.

use std::path::Path;

use teasup_common::{Error, Result};

/// Load allowed master fingerprints. `Err(InvalidInput)` means a file exists
/// but lists nobody: fail closed instead of trusting everyone.
pub fn load_allowed(dir: &Path) -> Result<Vec<String>> {
    let path = dir.join("allowed_masters.txt");
    if !path.exists() {
        return Ok(Vec::new());
    }
    let text = std::fs::read_to_string(&path).map_err(Error::Io)?;
    let list: Vec<String> = text
        .lines()
        .map(|l| l.split('#').next().unwrap_or("").trim().to_ascii_lowercase())
        .filter(|l| !l.is_empty())
        .collect();
    if list.is_empty() {
        return Err(Error::InvalidInput(
            "allowed_masters.txt has no fingerprints".into(),
        ));
    }
    Ok(list)
}

/// Whether `fp` is in the allow-list, or (empty list) equals the pinned master.
pub fn is_allowed(allowed: &[String], pinned: &str, fp: &str) -> bool {
    let fp = fp.to_ascii_lowercase();
    if allowed.is_empty() {
        fp == pinned.to_ascii_lowercase()
    } else {
        allowed.contains(&fp)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_list_falls_back_to_pinned() {
        assert!(is_allowed(&[], "AA", "aa"));
        assert!(!is_allowed(&[], "AA", "bb"));
        assert!(is_allowed(&["bb".into()], "AA", "BB"));
        assert!(!is_allowed(&["bb".into()], "AA", "aa"));
    }

    #[test]
    fn file_with_no_entries_is_an_error() {
        let dir = std::env::temp_dir().join(format!("teasup-allow-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        assert!(load_allowed(&dir).unwrap().is_empty());
        std::fs::write(dir.join("allowed_masters.txt"), "# only comment\n\n").unwrap();
        assert!(load_allowed(&dir).is_err());
        std::fs::write(dir.join("allowed_masters.txt"), "AA # teacher\nbb\n").unwrap();
        assert_eq!(load_allowed(&dir).unwrap(), vec!["aa", "bb"]);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
