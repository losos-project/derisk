//! The bar's line to the session, over the agent socket.

use std::{
    io::{BufRead, BufReader, Write},
    os::unix::net::UnixStream,
    path::PathBuf,
    sync::Mutex,
};

use derisk_bar::{Bar, Press};
use serde_json::Value;

/// A connection to the running session. It is shared between the polling
/// task and the clicks, which take turns on it.
pub struct Link {
    stream: Mutex<Option<BufReader<UnixStream>>>,
    path: PathBuf,
}

impl Link {
    /// A link to the session whose socket is at the default path.
    #[must_use]
    pub fn new() -> Self {
        let dir = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from);
        Self {
            stream: Mutex::new(None),
            path: dir.unwrap_or_default().join("derisk/agent.sock"),
        }
    }

    /// The bar now, or `None` when the session cannot be reached. `tray` is
    /// the tray generation the caller holds.
    pub fn bar(&self, tray: Option<u64>) -> Option<Bar> {
        let reply = self.ask(&Bar::request(tray))?;
        serde_json::from_value(reply).ok()
    }

    /// Tells the session what the person did.
    pub fn press(&self, press: &Press) {
        self.ask(&press.request());
    }

    /// Sends one request line and returns the `result` of its reply. A
    /// broken connection is dropped, so the next request reconnects.
    fn ask(&self, line: &str) -> Option<Value> {
        let mut slot = self.stream.lock().ok()?;
        if slot.is_none() {
            *slot = UnixStream::connect(&self.path).ok().map(BufReader::new);
        }
        let reply = slot
            .as_mut()
            .and_then(|stream| Self::exchange(stream, line));
        if reply.is_none() {
            *slot = None;
        }
        let mut reply = reply?;
        reply.get("ok")?.as_bool()?.then(|| reply["result"].take())
    }

    fn exchange(stream: &mut BufReader<UnixStream>, line: &str) -> Option<Value> {
        let writer = stream.get_mut();
        writer.write_all(line.as_bytes()).ok()?;
        writer.write_all(b"\n").ok()?;
        let mut reply = String::new();
        (stream.read_line(&mut reply).ok()? > 0).then_some(())?;
        serde_json::from_str(&reply).ok()
    }
}

impl Default for Link {
    fn default() -> Self {
        Self::new()
    }
}
