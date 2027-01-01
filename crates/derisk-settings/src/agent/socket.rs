//! Finding the socket, and a request on it.

use std::{
    io::{BufRead, BufReader, Error, ErrorKind, Write},
    os::unix::net::UnixStream,
    path::PathBuf,
    time::Duration,
};

use derisk_words::t;
use serde_json::Value;

/// The session, as its agent socket answers for it.
pub(crate) enum Agent {}

impl Agent {
    /// `$DERISK_AGENT_SOCKET`, else `$XDG_RUNTIME_DIR/derisk/agent.sock`,
    /// the lookup derisk makes.
    fn socket() -> Option<PathBuf> {
        if let Some(path) = derisk_sys::env::var_os("DERISK_AGENT_SOCKET") {
            return Some(path.into());
        }
        let dir = derisk_sys::env::var_os("XDG_RUNTIME_DIR")?;
        Some(PathBuf::from(dir).join("derisk").join("agent.sock"))
    }

    /// Sends one request and returns its `result`.
    pub(crate) fn call(request: &Value) -> Result<Value, String> {
        // The session answers between frames; one that does not within
        // this is not going to.
        Self::call_within(Duration::from_secs(5), request)
    }

    /// As [`Agent::call`], for a request that may take as long as `patience`.
    pub(crate) fn call_within(patience: Duration, request: &Value) -> Result<Value, String> {
        let path = Self::socket().ok_or("XDG_RUNTIME_DIR is not set")?;
        let mut stream = UnixStream::connect(&path).map_err(|e| e.to_string())?;
        let _ = stream.set_read_timeout(Some(patience));
        writeln!(stream, "{request}").map_err(|e| e.to_string())?;
        let mut line = String::new();
        BufReader::new(stream)
            .read_line(&mut line)
            .map_err(|e| Self::unheard(&e))?;
        let mut reply: Value = serde_json::from_str(&line).map_err(|e| e.to_string())?;
        if reply["ok"] == Value::Bool(true) {
            Ok(reply["result"].take())
        } else {
            Err(reply["error"].as_str().unwrap_or("refused").to_owned())
        }
    }

    /// Why no answer came. Of a wait that ended the system only says that
    /// something is unavailable for now.
    fn unheard(error: &Error) -> String {
        match error.kind() {
            ErrorKind::WouldBlock | ErrorKind::TimedOut => {
                t!("The desktop did not answer in time").to_owned()
            }
            _ => error.to_string(),
        }
    }
}
