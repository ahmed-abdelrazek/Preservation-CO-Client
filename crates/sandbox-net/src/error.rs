//! Typed error enum for `sandbox-net` transport, protocol, and state operations.
use std::fmt;

#[derive(Debug)]
pub enum NetError {
    Io(std::io::Error),
    Cancelled,
    LockPoisoned(&'static str),
    Rejected {
        code: u32,
    },
    /// A stale click or a full command queue. Only rapid input handlers
    /// opt into discarding these refusals silently.
    InputBusy(&'static str),
    Protocol(String),
}

impl NetError {
    pub fn is_retryable_io(&self) -> bool {
        matches!(
            self,
            Self::Io(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::TimedOut
                        | std::io::ErrorKind::UnexpectedEof
                        | std::io::ErrorKind::ConnectionReset
                )
        )
    }

    pub fn is_cancelled(&self) -> bool {
        matches!(self, Self::Cancelled)
    }
}

impl fmt::Display for NetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "{error}"),
            Self::Cancelled => f.write_str("Connection cancelled"),
            Self::LockPoisoned(name) => write!(f, "{name} lock failed"),
            Self::Rejected { code } => {
                write!(f, "Login rejected by the account server (code {code})")
            }
            Self::InputBusy(message) => f.write_str(message),
            Self::Protocol(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for NetError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            _ => None,
        }
    }
}

impl From<std::io::Error> for NetError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<&'static str> for NetError {
    fn from(message: &'static str) -> Self {
        Self::Protocol(message.to_owned())
    }
}

impl From<String> for NetError {
    fn from(message: String) -> Self {
        Self::Protocol(message)
    }
}

impl From<std::str::Utf8Error> for NetError {
    fn from(error: std::str::Utf8Error) -> Self {
        Self::Protocol(error.to_string())
    }
}

impl From<std::net::AddrParseError> for NetError {
    fn from(error: std::net::AddrParseError) -> Self {
        Self::Protocol(error.to_string())
    }
}

impl From<std::array::TryFromSliceError> for NetError {
    fn from(error: std::array::TryFromSliceError) -> Self {
        Self::Protocol(error.to_string())
    }
}

impl From<std::num::TryFromIntError> for NetError {
    fn from(error: std::num::TryFromIntError) -> Self {
        Self::Protocol(error.to_string())
    }
}

impl From<std::num::ParseIntError> for NetError {
    fn from(error: std::num::ParseIntError) -> Self {
        Self::Protocol(error.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::NetError;
    use std::error::Error;

    #[test]
    fn net_error_formats_and_classifies_variants() {
        assert_eq!(NetError::Cancelled.to_string(), "Connection cancelled");
        assert!(NetError::Cancelled.is_cancelled());
        assert!(!NetError::Cancelled.is_retryable_io());

        assert_eq!(
            NetError::LockPoisoned("Movement").to_string(),
            "Movement lock failed"
        );
        assert_eq!(
            NetError::Rejected { code: 12 }.to_string(),
            "Login rejected by the account server (code 12)"
        );

        let timeout = NetError::from(std::io::Error::new(
            std::io::ErrorKind::TimedOut,
            "timed out",
        ));
        assert!(timeout.is_retryable_io());
        assert!(timeout.source().is_some());

        let refused = NetError::from(std::io::Error::new(
            std::io::ErrorKind::ConnectionRefused,
            "refused",
        ));
        assert!(!refused.is_retryable_io());

        let protocol = NetError::from("Bad packet");
        assert_eq!(protocol.to_string(), "Bad packet");
        assert!(protocol.source().is_none());
    }
}
