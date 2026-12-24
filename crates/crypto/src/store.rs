//! On-disk storage for identities (DPAPI-protected seed) and pinned peer certs.

use crate::{Error, Result};

/// Save a 32-byte identity seed DPAPI-protected to `path`.
pub fn save_seed(path: &str, seed: &[u8; 32]) -> Result<()> {
    let sealed = crate::dpapi::protect(seed)?;
    std::fs::write(path, sealed).map_err(Error::Io)?;
    Ok(())
}

/// Load a 32-byte seed from `path` (DPAPI-unprotect).
pub fn load_seed(path: &str) -> Result<[u8; 32]> {
    let sealed = std::fs::read(path).map_err(Error::Io)?;
    let raw = crate::dpapi::unprotect(&sealed)?;
    raw.try_into()
        .map_err(|_| Error::Crypto("invalid seed length".into()))
}

/// Save raw DER bytes (e.g. a pinned peer certificate).
pub fn save_der(path: &str, der: &[u8]) -> Result<()> {
    std::fs::write(path, der).map_err(Error::Io)?;
    Ok(())
}

/// Load raw DER bytes.
pub fn load_der(path: &str) -> Result<Vec<u8>> {
    std::fs::read(path).map_err(Error::Io)
}

/// Load an identity seed from `path`, or generate and save a new one.
pub fn load_or_create_identity(path: &str) -> Result<crate::Identity> {
    if let Ok(seed) = load_seed(path) {
        return Ok(crate::Identity::from_seed(seed));
    }
    let id = crate::Identity::generate();
    let seed = id.seed();
    save_seed(path, &seed)?;
    Ok(id)
}
