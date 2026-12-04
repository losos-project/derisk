//! The derisk agent socket (`$XDG_RUNTIME_DIR/derisk/agent.sock`), which the
//! webview chrome reads its state from and sends actions to.
//!
//! One JSON request per line, one response per line:
//! `{"ok":true,"result":...}` or `{"ok":false,"error":"..."}`. One
//! connection per request, as `derisk send` does.

use std::{
    env,
    io::{BufRead, BufReader, Write},
    os::unix::net::UnixStream,
    path::PathBuf,
    time::Duration,
};

use serde_json::Value;

/// Where the agent socket is: `$DERISK_AGENT_SOCKET`, else
/// `$XDG_RUNTIME_DIR/derisk/agent.sock`.
pub fn socket_path() -> Result<PathBuf, String> {
    if let Some(path) = env::var_os("DERISK_AGENT_SOCKET") {
        return Ok(PathBuf::from(path));
    }
    let runtime = env::var_os("XDG_RUNTIME_DIR")
        .ok_or_else(|| "neither DERISK_AGENT_SOCKET nor XDG_RUNTIME_DIR is set".to_owned())?;
    Ok(PathBuf::from(runtime).join("derisk").join("agent.sock"))
}

/// Sends one request and returns its `result`.
pub fn request(request: &Value) -> Result<Value, String> {
    let path = socket_path()?;
    let mut stream = UnixStream::connect(&path)
        .map_err(|e| format!("connecting to {}: {e}", path.display()))?;
    let timeout = Some(Duration::from_secs(5));
    let _ = stream.set_read_timeout(timeout);
    let _ = stream.set_write_timeout(timeout);
    let mut line = serde_json::to_string(request).map_err(|e| e.to_string())?;
    line.push('\n');
    stream
        .write_all(line.as_bytes())
        .map_err(|e| format!("sending to the agent socket: {e}"))?;
    let mut response = String::new();
    BufReader::new(&stream)
        .read_line(&mut response)
        .map_err(|e| format!("reading from the agent socket: {e}"))?;
    let response: Value = serde_json::from_str(&response)
        .map_err(|e| format!("the agent socket's answer is not JSON: {e}"))?;
    if response.get("ok").and_then(Value::as_bool) == Some(true) {
        Ok(response.get("result").cloned().unwrap_or(Value::Null))
    } else {
        Err(response
            .get("error")
            .and_then(Value::as_str)
            .unwrap_or("the agent socket refused the request")
            .to_owned())
    }
}

/// The role the compositor started this client with (`MCSAPI_ROLE`):
/// `panel`, `overlay` or `app`.
pub fn role() -> String {
    env::var("MCSAPI_ROLE").unwrap_or_else(|_| "panel".to_owned())
}
