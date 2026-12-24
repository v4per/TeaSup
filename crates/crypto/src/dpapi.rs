//! DPAPI helpers for protecting private keys at rest on Windows.

use crate::{Error, Result};

/// Encrypt `plain` with the current user's DPAPI key (user scope).
pub fn protect(plain: &[u8]) -> Result<Vec<u8>> {
    imp::protect(plain)
}

/// Decrypt data previously produced by [`protect`].
pub fn unprotect(protected: &[u8]) -> Result<Vec<u8>> {
    imp::unprotect(protected)
}

#[cfg(windows)]
mod imp {
    use super::{Error, Result};
    use windows::Win32::Foundation::{LocalFree, HLOCAL};
    use windows::Win32::Security::Cryptography::{
        CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
    };

    pub fn protect(plain: &[u8]) -> Result<Vec<u8>> {
        unsafe {
            let input = CRYPT_INTEGER_BLOB {
                cbData: plain.len() as u32,
                pbData: plain.as_ptr() as *mut u8,
            };
            let mut output = CRYPT_INTEGER_BLOB::default();
            CryptProtectData(
                &input,
                None,
                None,
                None,
                None,
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            )
            .map_err(|e| Error::Crypto(format!("CryptProtectData: {e}")))?;
            let bytes = std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec();
            let _ = LocalFree(Some(HLOCAL(output.pbData as *mut core::ffi::c_void)));
            Ok(bytes)
        }
    }

    pub fn unprotect(protected: &[u8]) -> Result<Vec<u8>> {
        unsafe {
            let input = CRYPT_INTEGER_BLOB {
                cbData: protected.len() as u32,
                pbData: protected.as_ptr() as *mut u8,
            };
            let mut output = CRYPT_INTEGER_BLOB::default();
            CryptUnprotectData(
                &input,
                None,
                None,
                None,
                None,
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            )
            .map_err(|e| Error::Crypto(format!("CryptUnprotectData: {e}")))?;
            let bytes = std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec();
            let _ = LocalFree(Some(HLOCAL(output.pbData as *mut core::ffi::c_void)));
            Ok(bytes)
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use super::{Error, Result};

    pub fn protect(_plain: &[u8]) -> Result<Vec<u8>> {
        Err(Error::Crypto("DPAPI is only available on Windows".into()))
    }

    pub fn unprotect(_protected: &[u8]) -> Result<Vec<u8>> {
        Err(Error::Crypto("DPAPI is only available on Windows".into()))
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn dpapi_roundtrip() {
        let msg = b"secret-key-material";
        let enc = protect(msg).unwrap();
        assert_ne!(enc, msg);
        let dec = unprotect(&enc).unwrap();
        assert_eq!(dec, msg);
    }
}
