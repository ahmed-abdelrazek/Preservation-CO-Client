//! TLS 1.3 client configuration and blocking handshake helper for modern sessions.
use crate::Result;
use crate::profile::TlsConfig;
use rustls::RootCertStore;
use rustls_pki_types::pem::PemObject;
use rustls_pki_types::{CertificateDer, ServerName};
use std::io::ErrorKind;
use std::net::TcpStream;
use std::sync::Arc;
use std::time::Instant;

/// Builds a strict TLS 1.3 `ClientConfig` (0-RTT disabled, verified server identity).
pub fn client_config(tls: &TlsConfig) -> Result<Arc<rustls::ClientConfig>> {
    let mut roots = RootCertStore::empty();
    if let Some(pem) = &tls.ca_pem {
        let mut count = 0usize;
        for cert in CertificateDer::pem_slice_iter(pem) {
            let cert = cert.map_err(|e| format!("Invalid TLS CA certificate PEM: {e}"))?;
            roots
                .add(cert)
                .map_err(|e| format!("Invalid TLS CA certificate: {e}"))?;
            count += 1;
        }
        if count == 0 {
            return Err("TLS CA certificate file contains no certificates".into());
        }
    } else {
        roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    }

    let provider = Arc::new(rustls_graviola::default_provider());
    let mut config = rustls::ClientConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&rustls::version::TLS13])
        .map_err(|e| format!("TLS 1.3 configuration failed: {e}"))?
        .with_root_certificates(roots)
        .with_no_client_auth();
    config.enable_early_data = false;
    Ok(Arc::new(config))
}

/// Parses a DNS hostname or IP literal into a `ServerName` for TLS SNI/SAN verification.
pub fn server_name(host: &str) -> Result<ServerName<'static>> {
    ServerName::try_from(host.to_owned())
        .map_err(|_| format!("Invalid TLS server name: {host}").into())
}

/// Completes a blocking TLS 1.3 handshake within `deadline`, checking `active` between steps.
pub(crate) fn connect_tls(
    mut stream: TcpStream,
    host: &str,
    config: Arc<rustls::ClientConfig>,
    deadline: Instant,
    active: impl Fn() -> Result<()>,
) -> Result<rustls::StreamOwned<rustls::ClientConnection, TcpStream>> {
    let mut conn = rustls::ClientConnection::new(config, server_name(host)?)
        .map_err(|e| format!("TLS connection setup failed: {e}"))?;
    while conn.is_handshaking() {
        active()?;
        if Instant::now() >= deadline {
            return Err(std::io::Error::new(ErrorKind::TimedOut, "TLS handshake timed out").into());
        }
        match conn.complete_io(&mut stream) {
            Ok(_) => {}
            Err(e)
                if matches!(
                    e.kind(),
                    ErrorKind::WouldBlock | ErrorKind::TimedOut | ErrorKind::Interrupted
                ) => {}
            Err(e) => return Err(e.into()),
        }
    }
    Ok(rustls::StreamOwned::new(conn, stream))
}
