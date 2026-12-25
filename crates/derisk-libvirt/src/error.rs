//! Why a call failed.

use std::{fmt, io};

#[cfg(doc)]
use crate::code;
use crate::xdr::Decoder;

pub type Result<T, E = Error> = std::result::Result<T, E>;

/// Why a call failed.
#[derive(Debug)]
pub enum Error {
    /// The socket: no daemon, no permission, or it went away.
    Io(io::Error),
    /// The daemon said something this does not understand.
    Protocol(String),
    /// The daemon wants authentication this cannot give.
    Auth(String),
    /// libvirt reported an error: a `virErrorNumber` and its message.
    Libvirt { code: i32, message: String },
}

impl Error {
    /// libvirt's error number, for an error libvirt reported. [`code`] names
    /// the ones worth telling apart.
    pub fn code(&self) -> Option<i32> {
        match self {
            Error::Libvirt { code, .. } => Some(*code),
            _ => None,
        }
    }

    /// The message alone, as `virErrorPtr->message` has it.
    pub fn message(&self) -> String {
        match self {
            Error::Libvirt { message, .. } => message.clone(),
            other => other.to_string(),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(error) => write!(f, "cannot reach libvirt: {error}"),
            Error::Protocol(what) => write!(f, "libvirt's reply is not understood: {what}"),
            Error::Auth(what) => write!(f, "libvirt wants authentication: {what}"),
            Error::Libvirt { message, .. } => f.write_str(message),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Io(error) => Some(error),
            _ => None,
        }
    }
}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Error {
        Error::Io(error)
    }
}

/// `remote_error`: code, domain, message, level, and four more fields that
/// only say which object the error is about.
pub(crate) fn libvirt_error(body: &mut Decoder) -> Error {
    let read = |body: &mut Decoder| -> Result<(i32, String)> {
        let code = body.i32()?;
        let _domain = body.i32()?;
        let message = body.optional_string()?;
        Ok((code, message.unwrap_or_default()))
    };
    match read(body) {
        Ok((code, message)) => Error::Libvirt { code, message },
        Err(error) => error,
    }
}
