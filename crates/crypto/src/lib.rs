//! Cryptography primitives for TeaSup:
//! - Ed25519 long-term identity (application auth / challenge-response)
//! - Self-signed X.509 certificate for TLS pinning (peer cert is its own trust root)
//! - SHA-256 fingerprints
//! - DPAPI protection for private keys at rest (Windows)

use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use rand::rngs::OsRng;
use sha2::{Digest, Sha256};
use std::fmt;

pub mod dpapi;
pub mod store;

pub type Result<T> = teasup_common::Result<T>;
pub type Error = teasup_common::Error;

/// Long-term Ed25519 identity (private + derived public key).
#[derive(Clone)]
pub struct Identity {
    signing: SigningKey,
}

impl Identity {
    /// Generate a fresh random identity.
    pub fn generate() -> Self {
        Self {
            signing: SigningKey::generate(&mut OsRng),
        }
    }

    /// Reconstruct from a 32-byte seed.
    pub fn from_seed(seed: [u8; 32]) -> Self {
        Self {
            signing: SigningKey::from_bytes(&seed),
        }
    }

    /// Raw 32-byte signing-key seed.
    pub fn seed(&self) -> [u8; 32] {
        self.signing.to_bytes()
    }

    pub fn public(&self) -> PublicKey {
        PublicKey(self.signing.verifying_key())
    }

    /// Sign an arbitrary message.
    pub fn sign(&self, msg: &[u8]) -> [u8; 64] {
        self.signing.sign(msg).to_bytes()
    }

    /// Hex-encoded SHA-256 fingerprint of the public key.
    pub fn fingerprint(&self) -> String {
        self.public().fingerprint()
    }
}

/// Public half of an [`Identity`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PublicKey(pub VerifyingKey);

impl PublicKey {
    pub fn from_bytes(bytes: [u8; 32]) -> Result<Self> {
        VerifyingKey::from_bytes(&bytes)
            .map(PublicKey)
            .map_err(|e| Error::Crypto(format!("invalid public key: {e}")))
    }

    pub fn to_bytes(&self) -> [u8; 32] {
        self.0.to_bytes()
    }

    pub fn verify(&self, msg: &[u8], sig: &[u8; 64]) -> bool {
        let s = Signature::from_bytes(sig);
        self.0.verify(msg, &s).is_ok()
    }

    /// Hex-encoded SHA-256 fingerprint of the raw public key bytes.
    pub fn fingerprint(&self) -> String {
        hex_encode(&Sha256::digest(self.0.to_bytes()))
    }
}

impl fmt::Display for PublicKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.fingerprint())
    }
}

/// Hex-encode bytes (lowercase).
pub fn hex_encode(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        use std::fmt::Write as _;
        let _ = write!(s, "{b:02x}");
    }
    s
}

/// Self-signed TLS material derived from an [`Identity`] (Ed25519).
///
/// The certificate *is* the pinned peer identity: verifiers put the expected
/// peer certificate into their trust store, so only that exact cert is accepted.
pub struct TlsIdentity {
    pub cert_der: Vec<u8>,
    pub key_der: Vec<u8>,
}

impl TlsIdentity {
    /// Build a self-signed certificate + PKCS#8 key from an Ed25519 identity.
    pub fn from_identity(id: &Identity) -> Result<Self> {
        let der = pkcs8_ed25519(id);
        let pkcs8 = rustls_pki_types::PrivatePkcs8KeyDer::from(der.clone());
        let key_pair = rcgen::KeyPair::from_pkcs8_der_and_sign_algo(&pkcs8, &rcgen::PKCS_ED25519)
            .map_err(|e| Error::Crypto(format!("rcgen key: {e}")))?;
        let mut params = rcgen::CertificateParams::new(vec!["teasup".to_string()])
            .map_err(|e| Error::Crypto(format!("rcgen params: {e}")))?;
        params.is_ca = rcgen::IsCa::Ca(rcgen::BasicConstraints::Unconstrained);
        params.key_usages = vec![
            rcgen::KeyUsagePurpose::DigitalSignature,
            rcgen::KeyUsagePurpose::KeyCertSign,
        ];
        let cert = params
            .self_signed(&key_pair)
            .map_err(|e| Error::Crypto(format!("rcgen self-sign: {e}")))?;
        Ok(Self {
            cert_der: cert.der().to_vec(),
            key_der: der,
        })
    }
}

/// Build a PKCS#8 v2 DER wrapper for an Ed25519 signing key.
fn pkcs8_ed25519(id: &Identity) -> Vec<u8> {
    // Fixed 16-byte PKCS#8 header for Ed25519 followed by the 32-byte seed.
    const PREFIX: [u8; 16] = [
        0x30, 0x2e, 0x02, 0x01, 0x00, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x04, 0x22, 0x04, 0x20,
    ];
    let mut out = Vec::with_capacity(48);
    out.extend_from_slice(&PREFIX);
    out.extend_from_slice(&id.seed());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sign_verify_roundtrip() {
        let id = Identity::generate();
        let msg = b"teasup challenge";
        let sig = id.sign(msg);
        assert!(id.public().verify(msg, &sig));
        assert!(!id.public().verify(b"tampered", &sig));
    }

    #[test]
    fn wrong_identity_rejected() {
        let a = Identity::generate();
        let b = Identity::generate();
        let sig = a.sign(b"msg");
        assert!(!b.public().verify(b"msg", &sig));
    }

    #[test]
    fn seed_roundtrip() {
        let id = Identity::generate();
        let seed = id.seed();
        let id2 = Identity::from_seed(seed);
        assert_eq!(id.fingerprint(), id2.fingerprint());
    }

    #[test]
    fn tls_identity_generated() {
        let id = Identity::generate();
        let tls = TlsIdentity::from_identity(&id).unwrap();
        assert!(!tls.cert_der.is_empty());
        assert!(!tls.key_der.is_empty());
        // self-signed cert parses and contains the public key
        let (_, cert) = x509_parser::parse_x509_certificate(&tls.cert_der).unwrap();
        assert_eq!(cert.public_key().subject_public_key.data.len(), 32);
    }
}
