//! QUIC + TLS 1.3 transport with Ed25519 self-signed certificate pinning.
//!
//! Both peers present a self-signed cert derived from their long-term Ed25519
//! identity. Each side pins the exact DER of the peer certificate it expects,
//! so no CA is required and no other identity is accepted. TLS 1.3 is the only
//! permitted protocol version.

use std::net::SocketAddr;
use std::sync::Arc;

use quinn::crypto::rustls::{QuicClientConfig, QuicServerConfig};
use quinn::{Endpoint, RecvStream, SendStream, TransportConfig};
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::{verify_tls12_signature, verify_tls13_signature, CryptoProvider};
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer, ServerName, UnixTime};
use rustls::server::danger::{ClientCertVerified, ClientCertVerifier};
use rustls::{DigitallySignedStruct, DistinguishedName, Error as TlsError, SignatureScheme};

use teasup_common::Result;
use teasup_crypto::{Identity, TlsIdentity};

pub mod file_transfer;

#[allow(deprecated)]
fn provider() -> Arc<CryptoProvider> {
    Arc::new(rustls::crypto::ring::default_provider())
}

#[allow(deprecated)]
fn algs() -> rustls::crypto::WebPkiSupportedAlgorithms {
    rustls::crypto::ring::default_provider().signature_verification_algorithms
}

/// Verifier that accepts exactly one pinned server certificate (DER bytes).
#[derive(Debug)]
struct PinnedServerVerifier {
    expected: Vec<u8>,
}

impl ServerCertVerifier for PinnedServerVerifier {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        _ocsp_response: &[u8],
        _now: UnixTime,
    ) -> std::result::Result<ServerCertVerified, TlsError> {
        if end_entity.as_ref() == self.expected.as_slice() {
            Ok(ServerCertVerified::assertion())
        } else {
            Err(TlsError::General("pinned server certificate mismatch".into()))
        }
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> std::result::Result<HandshakeSignatureValid, TlsError> {
        verify_tls12_signature(message, cert, dss, &algs())
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> std::result::Result<HandshakeSignatureValid, TlsError> {
        verify_tls13_signature(message, cert, dss, &algs())
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        algs().supported_schemes()
    }
}

/// Verifier that accepts exactly one pinned client certificate (DER bytes).
#[derive(Debug)]
struct PinnedClientVerifier {
    expected: Vec<u8>,
}

impl ClientCertVerifier for PinnedClientVerifier {
    fn root_hint_subjects(&self) -> &[DistinguishedName] {
        &[]
    }

    fn verify_client_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        _now: UnixTime,
    ) -> std::result::Result<ClientCertVerified, TlsError> {
        if end_entity.as_ref() == self.expected.as_slice() {
            Ok(ClientCertVerified::assertion())
        } else {
            Err(TlsError::General("pinned client certificate mismatch".into()))
        }
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> std::result::Result<HandshakeSignatureValid, TlsError> {
        verify_tls12_signature(message, cert, dss, &algs())
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> std::result::Result<HandshakeSignatureValid, TlsError> {
        verify_tls13_signature(message, cert, dss, &algs())
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        algs().supported_schemes()
    }
}

fn key_der(key: &[u8]) -> PrivateKeyDer<'static> {
    PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(key.to_vec()))
}

fn transport_config() -> Arc<TransportConfig> {
    let mut cfg = TransportConfig::default();
    cfg.max_idle_timeout(Some(std::time::Duration::from_secs(30).try_into().unwrap()));
    cfg.keep_alive_interval(Some(std::time::Duration::from_secs(10)));
    Arc::new(cfg)
}

/// Build a QUIC server endpoint listening on `addr` with mutual pinning.
///
/// `server_cert_der` is the pinned client certificate the server accepts.
pub fn server_endpoint(
    listen_addr: SocketAddr,
    server: &TlsIdentity,
    pinned_client_cert_der: &[u8],
) -> Result<Endpoint> {
    let verifier = Arc::new(PinnedClientVerifier {
        expected: pinned_client_cert_der.to_vec(),
    });
    let mut tls = rustls::ServerConfig::builder_with_provider(provider())
        .with_protocol_versions(&[&rustls::version::TLS13])
        .map_err(tls_err)?
        .with_client_cert_verifier(verifier)
        .with_single_cert(
            vec![CertificateDer::from(server.cert_der.clone())],
            key_der(&server.key_der),
        )
        .map_err(tls_err)?;
    tls.alpn_protocols = vec![b"teasup/1".to_vec()];

    let quic_crypto = QuicServerConfig::try_from(tls).map_err(|e| err(format!("quic server: {e}")))?;
    let mut server_cfg = quinn::ServerConfig::with_crypto(Arc::new(quic_crypto));
    server_cfg.transport_config(transport_config());

    let ep = Endpoint::server(server_cfg, listen_addr).map_err(|e| err(format!("endpoint: {e}")))?;
    Ok(ep)
}

/// Build a QUIC client endpoint with server certificate pinning.
pub fn client_endpoint(client: &TlsIdentity, pinned_server_cert_der: &[u8]) -> Result<Endpoint> {
    let verifier = Arc::new(PinnedServerVerifier {
        expected: pinned_server_cert_der.to_vec(),
    });
    let mut tls = rustls::ClientConfig::builder_with_provider(provider())
        .with_protocol_versions(&[&rustls::version::TLS13])
        .map_err(tls_err)?
        .dangerous()
        .with_custom_certificate_verifier(verifier)
        .with_client_auth_cert(
            vec![CertificateDer::from(client.cert_der.clone())],
            key_der(&client.key_der),
        )
        .map_err(tls_err)?;
    tls.alpn_protocols = vec![b"teasup/1".to_vec()];

    let quic_crypto = QuicClientConfig::try_from(tls).map_err(|e| err(format!("quic client: {e}")))?;
    let mut client_cfg = quinn::ClientConfig::new(Arc::new(quic_crypto));
    client_cfg.transport_config(transport_config());

    let mut ep =
        Endpoint::client("0.0.0.0:0".parse().unwrap()).map_err(|e| err(format!("client endpoint: {e}")))?;
    ep.set_default_client_config(client_cfg);
    Ok(ep)
}

/// Connect to `addr` with the `teasup/1` ALPN.
pub async fn connect(ep: &Endpoint, addr: SocketAddr) -> Result<quinn::Connection> {
    let conn = ep
        .connect(addr, "teasup")
        .map_err(|e| err(format!("connect: {e}")))?
        .await
        .map_err(|e| err(format!("handshake: {e}")))?;
    Ok(conn)
}

/// Connect and perform a single framed echo round-trip (used by tests/health checks).
pub async fn echo_client(ep: &Endpoint, addr: SocketAddr, payload: &[u8], max: usize) -> Result<Vec<u8>> {
    let conn = connect(ep, addr).await?;
    let (mut send, mut recv) = conn.open_bi().await.map_err(|e| err(format!("open_bi: {e}")))?;
    framing::write_frame(&mut send, payload, max).await?;
    send.finish().map_err(|e| err(format!("finish: {e}")))?;
    let reply = framing::read_frame(&mut recv, max).await?;
    conn.close(0u32.into(), b"done");
    Ok(reply)
}

/// Server handler: read one framed message and echo it back.
pub async fn echo_server_stream(mut send: SendStream, mut recv: RecvStream, max: usize) -> Result<()> {
    let payload = framing::read_frame(&mut recv, max).await?;
    framing::write_frame(&mut send, &payload, max).await?;
    send.finish().map_err(|e| err(format!("finish: {e}")))?;
    // Wait until the peer has consumed the stream before dropping the connection.
    let _ = send.stopped().await;
    Ok(())
}

/// Async framing helpers over any tokio AsyncRead/AsyncWrite (quinn streams implement both).
pub mod framing {
    use teasup_common::{Error, Result};

    pub async fn write_frame<W: tokio::io::AsyncWrite + Unpin>(
        writer: &mut W,
        payload: &[u8],
        max: usize,
    ) -> Result<()> {
        teasup_protocol::codec::write_frame(writer, payload, max)
            .await
            .map_err(|e| Error::Transport(e.to_string()))
    }

    pub async fn read_frame<R: tokio::io::AsyncRead + Unpin>(reader: &mut R, max: usize) -> Result<Vec<u8>> {
        teasup_protocol::codec::read_frame(reader, max)
            .await
            .map_err(|e| Error::Transport(e.to_string()))
    }
}

fn tls_err<E: std::fmt::Display>(e: E) -> teasup_common::Error {
    err(format!("tls: {e}"))
}

fn err(msg: String) -> teasup_common::Error {
    teasup_common::Error::Transport(msg)
}

/// Build a TLS identity from an Ed25519 identity (convenience re-export).
pub fn tls_identity(id: &Identity) -> Result<TlsIdentity> {
    TlsIdentity::from_identity(id)
}

/// Application-level handshake: `system.hello` with the master's Ed25519
/// fingerprint. The service checks its allow-list and answers `auth.ok` or `AUTH_DENIED`.
pub async fn authenticate(conn: &quinn::Connection, master_fingerprint: &str) -> Result<()> {
    use prost::Message;
    let (mut send, mut recv) = conn.open_bi().await.map_err(|e| err(format!("open_bi: {e}")))?;
    let env = teasup_protocol::request(
        teasup_protocol::module::SYSTEM,
        teasup_protocol::action::HELLO,
        master_fingerprint.as_bytes().to_vec(),
    );
    let mut bytes = Vec::new();
    env.encode(&mut bytes)
        .map_err(|e| teasup_common::Error::Protocol(e.to_string()))?;
    framing::write_frame(&mut send, &bytes, teasup_common::limits::CONTROL_MAX).await?;
    send.finish().map_err(|e| err(format!("finish: {e}")))?;
    let reply = framing::read_frame(&mut recv, teasup_common::limits::CONTROL_MAX).await?;
    let resp = teasup_protocol::Envelope::decode(reply.as_slice())
        .map_err(|e| teasup_common::Error::Protocol(e.to_string()))?;
    match resp.body {
        Some(teasup_protocol::pb::envelope::Body::Response(r)) if r.code == 0 => Ok(()),
        Some(teasup_protocol::pb::envelope::Body::Response(r)) => Err(teasup_common::Error::Crypto(format!(
            "auth denied: {}",
            r.message
        ))),
        _ => Err(teasup_common::Error::Protocol("unexpected auth response".into())),
    }
}

/// Open a unidirectional media stream and send an encoded frame packet.
pub async fn send_media_once(conn: &quinn::Connection, payload: &[u8], max: usize) -> Result<()> {
    let mut send = conn.open_uni().await.map_err(|e| err(format!("open_uni: {e}")))?;
    framing::write_frame(&mut send, payload, max).await?;
    send.finish().map_err(|e| err(format!("finish: {e}")))?;
    Ok(())
}

/// Accept the next unidirectional media stream and read one frame packet.
pub async fn recv_media_once(conn: &quinn::Connection, max: usize) -> Result<Vec<u8>> {
    let mut recv = conn
        .accept_uni()
        .await
        .map_err(|e| err(format!("accept_uni: {e}")))?;
    framing::read_frame(&mut recv, max).await
}
