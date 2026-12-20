//! Live IPC client speaking JSON-lines over `derisk`'s agent socket.

use std::{
    io::{BufRead as _, BufReader, Write as _},
    os::unix::net::UnixStream,
    path::{Path, PathBuf},
    sync::mpsc,
    time::Duration,
};

use derisk_skydive::{OverlayPrimitive, SkydiveMode};
use serde_json::{Value, json};

pub use crate::skydive::events::{ScreenshotFrame, SkydiveEvent};

/// Desktop control surface used by `SkydiveRunner`.
pub trait DesktopClient {
    /// Activates Skydive in `mode`.
    fn skydive_start(&self, mode: SkydiveMode) -> Result<(), String>;
    /// Immediately stops Skydive and clears overlays.
    fn skydive_stop(&self) -> Result<(), String>;
    /// Replaces visible overlay annotations.
    fn overlay_set(&self, primitives: Vec<OverlayPrimitive>) -> Result<(), String>;
    /// Clears all overlay annotations.
    fn overlay_clear(&self) -> Result<(), String>;
    /// Captures a redacted screenshot with `exclude_overlay: true`.
    fn screenshot_clean(&self) -> Result<ScreenshotFrame, String>;
    /// Fetches the current AccessKit accessibility tree.
    fn tree(&self) -> Result<Value, String>;
    /// Injects synthetic pointer/keyboard events.
    fn input(&self, events: Vec<Value>) -> Result<(), String>;
    /// Performs an AccessKit element action.
    fn act(&self, element: u64, action: &str, value: Option<&str>) -> Result<(), String>;
    /// Drains any pending asynchronous Skydive events.
    fn poll_events(&self) -> Vec<SkydiveEvent>;
}

/// Live Unix-socket client for `$XDG_RUNTIME_DIR/derisk/agent.sock`.
pub struct UnixDesktopClient {
    socket_path: PathBuf,
    events: Option<mpsc::Receiver<SkydiveEvent>>,
}

impl UnixDesktopClient {
    /// Creates a client bound to `socket_path`.
    #[must_use]
    pub fn new(socket_path: PathBuf) -> Self {
        Self {
            socket_path,
            events: None,
        }
    }

    /// Resolves the default `$XDG_RUNTIME_DIR/derisk/agent.sock` path.
    pub fn default_socket() -> Result<PathBuf, String> {
        let dir = std::env::var_os("XDG_RUNTIME_DIR")
            .ok_or_else(|| "XDG_RUNTIME_DIR is not set".to_owned())?;
        Ok(PathBuf::from(dir).join("derisk").join("agent.sock"))
    }

    /// Attaches an event receiver channel.
    #[must_use]
    pub fn with_events(mut self, receiver: mpsc::Receiver<SkydiveEvent>) -> Self {
        self.events = Some(receiver);
        self
    }

    /// Sends one JSON-line request and returns `result` on `ok: true`.
    pub fn call(&self, request: &Value) -> Result<Value, String> {
        send_line(&self.socket_path, request)
    }
}

fn send_line(path: &Path, request: &Value) -> Result<Value, String> {
    let mut stream =
        UnixStream::connect(path).map_err(|e| format!("connecting to {}: {e}", path.display()))?;
    stream.set_read_timeout(Some(Duration::from_secs(15))).ok();
    stream.set_write_timeout(Some(Duration::from_secs(5))).ok();
    let line = format!("{request}\n");
    stream
        .write_all(line.as_bytes())
        .map_err(|e| format!("writing IPC request: {e}"))?;
    let mut reply = String::new();
    BufReader::new(stream)
        .read_line(&mut reply)
        .map_err(|e| format!("reading IPC reply: {e}"))?;
    let parsed: Value =
        serde_json::from_str(&reply).map_err(|e| format!("bad IPC JSON reply: {e}"))?;
    if parsed.get("ok").and_then(Value::as_bool) == Some(true) {
        Ok(parsed.get("result").cloned().unwrap_or(Value::Null))
    } else {
        let msg = parsed
            .get("error")
            .and_then(Value::as_str)
            .unwrap_or("unknown IPC error");
        Err(msg.to_owned())
    }
}

impl DesktopClient for UnixDesktopClient {
    fn skydive_start(&self, mode: SkydiveMode) -> Result<(), String> {
        self.call(&json!({"method": "skydive_start", "mode": mode}))?;
        Ok(())
    }
    fn skydive_stop(&self) -> Result<(), String> {
        self.call(&json!({"method": "skydive_stop"}))?;
        Ok(())
    }
    fn overlay_set(&self, primitives: Vec<OverlayPrimitive>) -> Result<(), String> {
        self.call(&json!({"method": "overlay_set", "primitives": primitives}))?;
        Ok(())
    }
    fn overlay_clear(&self) -> Result<(), String> {
        self.call(&json!({"method": "overlay_clear"}))?;
        Ok(())
    }
    fn screenshot_clean(&self) -> Result<ScreenshotFrame, String> {
        let res = self.call(&json!({
            "method": "screenshot",
            "inline": true,
            "exclude_overlay": true
        }))?;
        let png_base64 = res
            .get("png_base64")
            .and_then(Value::as_str)
            .ok_or_else(|| "screenshot reply missing png_base64".to_owned())?
            .to_owned();
        let width = res.get("width").and_then(Value::as_u64).unwrap_or(1280) as u32;
        let height = res.get("height").and_then(Value::as_u64).unwrap_or(800) as u32;
        Ok(ScreenshotFrame {
            width,
            height,
            png_base64,
        })
    }
    fn tree(&self) -> Result<Value, String> {
        self.call(&json!({"method": "tree"}))
    }
    fn input(&self, events: Vec<Value>) -> Result<(), String> {
        self.call(&json!({"method": "input", "events": events}))?;
        Ok(())
    }
    fn act(&self, element: u64, action: &str, value: Option<&str>) -> Result<(), String> {
        let mut req = json!({"method": "act", "element": element, "action": action});
        if let Some(val) = value {
            req["value"] = json!(val);
        }
        self.call(&req)?;
        Ok(())
    }
    fn poll_events(&self) -> Vec<SkydiveEvent> {
        let Some(rx) = &self.events else {
            return Vec::new();
        };
        let mut out = Vec::new();
        while let Ok(ev) = rx.try_recv() {
            out.push(ev);
        }
        out
    }
}
