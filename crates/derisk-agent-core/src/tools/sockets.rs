//! The sockets the Agent's window and derisk listen on, one JSON line each way.

use std::{
    io::{BufRead as _, BufReader, Write as _},
    os::unix::net::UnixStream,
    path::{Path, PathBuf},
    time::Duration,
};

use miette::{Context as _, IntoDiagnostic as _, Result, miette};
use serde_json::Value;

/// The socket the Agent's window listens on for preview and store messages.
pub fn control_socket() -> PathBuf {
    if let Some(path) = std::env::var_os("DERISK_AGENT_CONTROL_SOCKET") {
        return PathBuf::from(path);
    }
    let runtime =
        std::env::var_os("XDG_RUNTIME_DIR").map_or_else(std::env::temp_dir, PathBuf::from);
    runtime.join("derisk-agent").join("control.sock")
}

/// Sends one JSON line to the Agent's window and returns its reply.
///
/// # Errors
/// When no window listens, or it does not answer in time.
pub fn control(request: &Value) -> Result<Value> {
    exchange(&control_socket(), request, Duration::from_secs(10))
}

/// derisk's agent socket: `$DERISK_AGENT_SOCKET`, else
/// `$XDG_RUNTIME_DIR/derisk/agent.sock`, the same lookup `derisk ctl` uses.
fn derisk_socket() -> Result<PathBuf> {
    if let Some(path) = std::env::var_os("DERISK_AGENT_SOCKET") {
        return Ok(PathBuf::from(path));
    }
    let runtime = std::env::var_os("XDG_RUNTIME_DIR").context("XDG_RUNTIME_DIR is not set")?;
    Ok(PathBuf::from(runtime).join("derisk").join("agent.sock"))
}

pub(super) fn derisk(request: &Value) -> Result<Value> {
    let reply = exchange(&derisk_socket()?, request, Duration::from_secs(30))
        .context("derisk is not running in this session")?;
    if reply["ok"] == true {
        Ok(reply["result"].clone())
    } else {
        Err(miette!("derisk refused: {}", reply["error"]))
    }
}

fn exchange(socket: &Path, request: &Value, timeout: Duration) -> Result<Value> {
    let mut stream = UnixStream::connect(socket)
        .into_diagnostic()
        .with_context(|| format!("connecting to {}", socket.display()))?;
    stream.set_read_timeout(Some(timeout)).into_diagnostic()?;
    let mut line = request.to_string();
    line.push('\n');
    stream.write_all(line.as_bytes()).into_diagnostic()?;
    let mut reply = String::new();
    BufReader::new(stream)
        .read_line(&mut reply)
        .into_diagnostic()?;
    serde_json::from_str(&reply)
        .into_diagnostic()
        .with_context(|| format!("bad reply from {}", socket.display()))
}
