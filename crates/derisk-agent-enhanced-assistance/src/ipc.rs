//! Live IPC client speaking JSON-lines over `derisk`'s agent socket.

use std::{
    fmt,
    io::{BufRead as _, BufReader, Write as _},
    os::unix::net::UnixStream,
    path::{Path, PathBuf},
    sync::{Mutex, PoisonError, mpsc},
    time::Duration,
};

use derisk_enhanced_assistance::OverlayPrimitive;
use serde_json::{Value, json};

use crate::{
    desktop::{DesktopClient, DesktopError},
    events::{EnhancedAssistanceEvent, ScreenshotFrame},
    microphone::Microphone,
};

/// Live client for `$XDG_RUNTIME_DIR/derisk/agent.sock`, on one connection:
/// derisk knows Enhanced Assistance's agent by it, and cuts it off with it.
pub struct UnixDesktopClient {
    link: Mutex<Link>,
    events: Mutex<mpsc::Receiver<EnhancedAssistanceEvent>>,
}

struct Link {
    stream: UnixStream,
    replies: mpsc::Receiver<Value>,
}

impl UnixDesktopClient {
    /// Longer than reading every word on a big screen takes, which derisk
    /// does to black the secrets out.
    const PATIENCE: Duration = Duration::from_mins(2);

    /// Connects to the session whose agent protocol is on `socket`. The
    /// microphone follows the person's button in the pill from here on.
    ///
    /// # Errors
    /// When nothing listens on `socket`.
    pub fn connect(socket: &Path) -> Result<Self, DesktopError> {
        let gone = |e| DesktopError::Gone(format!("connecting to {}: {e}", socket.display()));
        let stream = UnixStream::connect(socket).map_err(gone)?;
        let reader = stream.try_clone().map_err(gone)?;
        let (reply, replies) = mpsc::channel();
        let (event, events) = mpsc::channel();
        std::thread::spawn(move || Self::listen(reader, &reply, &event));
        Ok(Self {
            link: Mutex::new(Link { stream, replies }),
            events: Mutex::new(events),
        })
    }

    /// Hands on what derisk says until it hangs up.
    fn listen(
        stream: UnixStream,
        replies: &mpsc::Sender<Value>,
        events: &mpsc::Sender<EnhancedAssistanceEvent>,
    ) {
        let mut microphone = Microphone::new(events.clone());
        for line in BufReader::new(stream).lines().map_while(Result::ok) {
            let Ok(said) = serde_json::from_str::<Value>(&line) else {
                continue;
            };
            if said.get("event").is_none() {
                let _ = replies.send(said);
                continue;
            }
            match EnhancedAssistanceEvent::from_json(&said) {
                Some(EnhancedAssistanceEvent::Microphone { listening }) => {
                    microphone.listen(listening);
                }
                Some(event) => drop(events.send(event)),
                None => {}
            }
        }
        let _ = events.send(EnhancedAssistanceEvent::Stopped {
            reason: "disconnected".to_owned(),
        });
    }

    /// Resolves the default `$XDG_RUNTIME_DIR/derisk/agent.sock` path.
    ///
    /// # Errors
    /// When `XDG_RUNTIME_DIR` is not set.
    pub fn default_socket() -> Result<PathBuf, String> {
        let dir = std::env::var_os("XDG_RUNTIME_DIR")
            .ok_or_else(|| "XDG_RUNTIME_DIR is not set".to_owned())?;
        Ok(PathBuf::from(dir).join("derisk").join("agent.sock"))
    }

    /// Sends one JSON-line request and returns `result` on `ok: true`.
    ///
    /// # Errors
    /// When derisk refuses, is gone, or does not answer in time.
    pub fn call(&self, request: &Value) -> Result<Value, DesktopError> {
        let gone = |e: &dyn fmt::Display| DesktopError::Gone(format!("derisk is gone: {e}"));
        let mut link = self.link.lock().unwrap_or_else(PoisonError::into_inner);
        let message = format!("{request}\n");
        link.stream
            .write_all(message.as_bytes())
            .map_err(|e| gone(&e))?;
        let reply = link.replies.recv_timeout(Self::PATIENCE).map_err(|e| {
            // A reply that comes after all would be taken for the next one's.
            let _ = link.stream.shutdown(std::net::Shutdown::Both);
            gone(&e)
        })?;
        if reply["ok"] == true {
            return Ok(reply.get("result").cloned().unwrap_or_default());
        }
        let why = reply["error"].as_str().unwrap_or("unknown IPC error");
        Err(DesktopError::Refused(why.to_owned()))
    }

    /// Becomes Enhanced Assistance's agent, and says how things stand: the `mode`, and
    /// what the person `asked` already.
    ///
    /// # Errors
    /// When derisk refuses or is gone.
    pub fn subscribe(&self) -> Result<Value, DesktopError> {
        self.call(&json!({"method": "enhanced_assistance_subscribe"}))
    }
}

impl Drop for UnixDesktopClient {
    /// Hangs up, which also ends the thread that listens.
    fn drop(&mut self) {
        let link = self.link.get_mut().unwrap_or_else(PoisonError::into_inner);
        let _ = link.stream.shutdown(std::net::Shutdown::Both);
    }
}

impl DesktopClient for UnixDesktopClient {
    fn status(&self, text: &str, listening: Option<bool>) -> Result<(), DesktopError> {
        let request =
            json!({"method": "enhanced_assistance_status", "text": text, "listening": listening});
        self.call(&request).map(drop)
    }
    fn overlay_set(&self, primitives: Vec<OverlayPrimitive>) -> Result<(), DesktopError> {
        self.call(&json!({"method": "overlay_set", "primitives": primitives}))
            .map(drop)
    }
    fn overlay_clear(&self) -> Result<(), DesktopError> {
        self.call(&json!({"method": "overlay_clear"})).map(drop)
    }
    fn screenshot_clean(&self, fit: u32) -> Result<ScreenshotFrame, DesktopError> {
        let shot = self.call(&json!({
            "method": "screenshot",
            "inline": true,
            "fit": fit,
            "exclude_overlay": true
        }))?;
        ScreenshotFrame::from_json(&shot)
            .ok_or_else(|| DesktopError::Refused("the screenshot has no picture".to_owned()))
    }
    fn tree(&self, leave: bool) -> Result<Value, DesktopError> {
        self.call(&json!({"method": "tree", "redact": leave}))
    }
    fn input(&self, events: Vec<Value>) -> Result<(), DesktopError> {
        self.call(&json!({"method": "input", "events": events}))
            .map(drop)
    }
    fn act(&self, element: u64, action: &str, value: Option<&str>) -> Result<(), DesktopError> {
        let mut request = json!({"method": "act", "element": element, "action": action});
        if let Some(value) = value {
            request["value"] = json!(value);
        }
        self.call(&request).map(drop)
    }
    fn review(&self, what: Option<&str>) -> Result<(), DesktopError> {
        self.call(&json!({"method": "enhanced_assistance_review", "what": what}))
            .map(drop)
    }
    fn stop(&self) -> Result<(), DesktopError> {
        self.call(&json!({"method": "enhanced_assistance_stop"}))
            .map(drop)
    }
    fn next_event(&self, patience: Duration) -> Option<EnhancedAssistanceEvent> {
        let events = self.events.lock().unwrap_or_else(PoisonError::into_inner);
        events.recv_timeout(patience).ok()
    }
}
