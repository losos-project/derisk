//! The socket `derisk-agent mcp` and a second `derisk-agent` reach the open
//! window through: one JSON request per connection, one JSON reply.

// One thread per connection, which only reads a line and waits for the reply.
#![allow(clippy::disallowed_methods)]

use std::{
    io::{BufRead as _, BufReader, Write as _},
    os::unix::net::UnixListener,
    sync::mpsc,
    time::Duration,
};

use serde_json::{Value, json};

/// How long a request waits for the window to answer.
const REPLY_TIMEOUT: Duration = Duration::from_secs(10);

/// A request and where to send its reply.
pub struct ControlRequest {
    /// What was asked: an object with a `method`.
    pub request: Value,
    /// Where the answer goes.
    pub reply: mpsc::Sender<Value>,
}

/// Listens on [`derisk_agent_core::tools::control_socket`] for `derisk-agent mcp`'s preview
/// and store messages and for `derisk-agent --ask`. `None` when another
/// window owns the socket, or none can be made.
#[must_use]
pub fn start() -> Option<mpsc::Receiver<ControlRequest>> {
    let path = derisk_agent_core::tools::control_socket();
    if let Some(parent) = path.parent()
        && let Err(error) = std::fs::create_dir_all(parent)
    {
        tracing::warn!("no control socket: {error}");
        return None;
    }
    // A socket left by an Agent window that crashed refuses connections; one that
    // answers belongs to an Agent window still running, which keeps it.
    if std::os::unix::net::UnixStream::connect(&path).is_ok() {
        tracing::warn!(
            "another Agent window owns {}; previews go there",
            path.display()
        );
        return None;
    }
    std::fs::remove_file(&path).ok();
    let listener = match UnixListener::bind(&path) {
        Ok(listener) => listener,
        Err(error) => {
            tracing::warn!("no control socket at {}: {error}", path.display());
            return None;
        }
    };
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        for stream in listener.incoming().map_while(Result::ok) {
            let sender = sender.clone();
            std::thread::spawn(move || serve(stream, &sender));
        }
    });
    Some(receiver)
}

fn serve(mut stream: std::os::unix::net::UnixStream, sender: &mpsc::Sender<ControlRequest>) {
    let mut line = String::new();
    let Ok(reader) = stream.try_clone() else {
        return;
    };
    if BufReader::new(reader).read_line(&mut line).is_err() {
        return;
    }
    let request = serde_json::from_str(&line).unwrap_or(Value::Null);
    let (reply, replied) = mpsc::channel();
    if sender.send(ControlRequest { request, reply }).is_err() {
        return;
    }
    let reply = replied
        .recv_timeout(REPLY_TIMEOUT)
        .unwrap_or_else(|_| json!({"ok": false, "error": "The Agent's window is busy"}));
    writeln!(stream, "{reply}").ok();
}
