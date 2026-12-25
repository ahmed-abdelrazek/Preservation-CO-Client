//! Connection profile, wire text encoding, and endpoint types.
use crate::Result;
use std::fmt;
use std::net::SocketAddr;
use std::path::Path;

const MAX_CA_PEM_BYTES: u64 = 1024 * 1024;

/// Wire string encoding for a session.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextEncoding {
    /// Original 5065 CP936/GBK encoding.
    #[default]
    Gbk,
    /// Modern strict UTF-8 encoding.
    Utf8,
}

/// Server endpoint accepting either an IP literal or a DNS hostname (with optional WebSocket path).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Endpoint {
    pub host: String,
    pub port: u16,
    pub path: Option<String>,
}

impl Endpoint {
    pub fn new(host: impl Into<String>, port: u16) -> Result<Self> {
        let raw = host.into();
        if raw.is_empty()
            || raw.len() > 253
            || !raw.is_ascii()
            || raw.chars().any(char::is_whitespace)
            || port == 0
        {
            return Err("Invalid server endpoint".into());
        }
        let (host, path) = if let Some(idx) = raw.find('/') {
            let (h, p) = raw.split_at(idx);
            if h.is_empty() {
                return Err("Invalid server endpoint".into());
            }
            (h.to_owned(), Some(p.to_owned()))
        } else {
            (raw, None)
        };
        Ok(Self { host, port, path })
    }

    pub fn ws_path(&self) -> &str {
        self.path.as_deref().unwrap_or("/")
    }
}

impl From<SocketAddr> for Endpoint {
    fn from(address: SocketAddr) -> Self {
        Self {
            host: address.ip().to_string(),
            port: address.port(),
            path: None,
        }
    }
}

impl fmt::Display for Endpoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.host.contains(':') {
            write!(f, "[{}]:{}", self.host, self.port)
        } else {
            write!(f, "{}:{}", self.host, self.port)
        }
    }
}

/// TLS 1.3 trust and framing configuration for modern connections.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TlsConfig {
    /// Optional custom Root CA PEM; when `None`, uses `webpki_roots`.
    pub ca_pem: Option<Vec<u8>>,
    /// When `true`, upgrades TLS 1.3 connections to RFC 6455 WebSocket (`wss://`).
    pub websocket: bool,
}

impl TlsConfig {
    /// Reads and validates a PEM file containing one or more CA certificates.
    pub fn from_ca_file(path: &Path) -> Result<Self> {
        let meta = std::fs::metadata(path)?;
        if meta.len() > MAX_CA_PEM_BYTES {
            return Err("TLS CA certificate file exceeds 1 MiB".into());
        }
        let pem = std::fs::read(path)?;
        let config = Self {
            ca_pem: Some(pem),
            websocket: false,
        };
        crate::tls::client_config(&config)?;
        Ok(config)
    }

    pub fn with_websocket(mut self, enabled: bool) -> Self {
        self.websocket = enabled;
        self
    }
}

/// Transport and wire-encoding profile for a session.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Profile {
    /// Original 5065 TCP + AccountCipher/RC5/DH/Blowfish-CFB64 + GBK.
    #[default]
    Legacy,
    /// Modern TLS 1.3 (raw or WebSocket) + plain length-framed packets + UTF-8.
    Modern(TlsConfig),
}

impl Profile {
    pub fn text_encoding(&self) -> TextEncoding {
        match self {
            Self::Legacy => TextEncoding::Gbk,
            Self::Modern(_) => TextEncoding::Utf8,
        }
    }

    pub fn is_modern(&self) -> bool {
        matches!(self, Self::Modern(_))
    }

    pub fn is_websocket(&self) -> bool {
        matches!(self, Self::Modern(tls) if tls.websocket)
    }
}
