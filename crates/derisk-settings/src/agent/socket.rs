//! Finding the socket, and a request on it.

use std::{
    io::{BufRead, BufReader, Write},
    os::unix::net::UnixStream,
    path::PathBuf,
    time::Duration,
};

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
        let path = Self::socket().ok_or("XDG_RUNTIME_DIR is not set")?;
        let mut stream = UnixStream::connect(&path).map_err(|e| e.to_string())?;
        // The session answers between frames; one that does not within
        // this is not going to.
        let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
        writeln!(stream, "{request}").map_err(|e| e.to_string())?;
        let mut line = String::new();
        BufReader::new(stream)
            .read_line(&mut line)
            .map_err(|e| e.to_string())?;
        let mut reply: Value = serde_json::from_str(&line).map_err(|e| e.to_string())?;
        if reply["ok"] == Value::Bool(true) {
            Ok(reply["result"].take())
        } else {
            Err(reply["error"].as_str().unwrap_or("refused").to_owned())
        }
    }
}
