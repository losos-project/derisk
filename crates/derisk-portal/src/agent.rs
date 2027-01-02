//! The running session's agent socket, for what only the compositor knows:
//! the pixels on screen and which apps have windows.
//!
//! The portal runs as the session user, the only one the socket admits, and
//! speaks the same JSON-lines protocol agents do (`derisk::ipc`): one
//! request line, one `{"ok":...}` line back.

use std::{collections::BTreeMap, path::PathBuf};

use derisk_dialogs::{Answer, Question};
use serde_json::{Value, json};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::{
        UnixStream,
        unix::{OwnedReadHalf, OwnedWriteHalf},
    },
};

/// The running session, by its agent socket.
#[derive(Clone, Debug)]
pub struct Session {
    socket: PathBuf,
}

impl Session {
    /// The one whose socket is at `socket`.
    #[must_use]
    pub const fn at(socket: PathBuf) -> Self {
        Self { socket }
    }

    /// This one: `$DERISK_AGENT_SOCKET`, else `$XDG_RUNTIME_DIR/derisk/agent.sock`,
    /// the same lookup `derisk` itself makes.
    #[must_use]
    pub fn find() -> Option<Self> {
        if let Some(path) = std::env::var_os("DERISK_AGENT_SOCKET") {
            return Some(Self::at(path.into()));
        }
        let dir = std::env::var_os("XDG_RUNTIME_DIR")?;
        Some(Self::at(
            PathBuf::from(dir).join("derisk").join("agent.sock"),
        ))
    }

    /// Sends one request and returns its `result`, or the session's error.
    ///
    /// # Errors
    /// Says why the session cannot be asked, or what it refused with.
    pub async fn call(&self, request: Value) -> Result<Value, String> {
        Ok(self.start(request).await?.0)
    }

    /// Has the person answer `question` in the session's own dialog. What it
    /// returns waits for that, and takes the question back when it is dropped.
    ///
    /// # Errors
    /// As [`Self::call`]'s, and then nobody was asked.
    pub async fn ask(&self, question: &Question) -> Result<Asked, String> {
        let request = json!({"method": "question", "question": question});
        let (_, lines, line) = self.start(request).await?;
        Ok(Asked { lines, _line: line })
    }

    /// Sends one request: its `result`, and the connection, on which events
    /// may follow.
    async fn start(
        &self,
        request: Value,
    ) -> Result<(Value, BufReader<OwnedReadHalf>, OwnedWriteHalf), String> {
        let path = &self.socket;
        let stream = UnixStream::connect(path)
            .await
            .map_err(|e| format!("cannot reach the derisk session at {}: {e}", path.display()))?;
        let (read, mut write) = stream.into_split();
        let mut line = request.to_string();
        line.push('\n');
        write
            .write_all(line.as_bytes())
            .await
            .map_err(|e| e.to_string())?;
        let mut reply = String::new();
        let mut read = BufReader::new(read);
        read.read_line(&mut reply)
            .await
            .map_err(|e| e.to_string())?;
        Ok((result(&reply)?, read, write))
    }

    /// What it has open.
    ///
    /// # Errors
    /// As [`Self::call`]'s.
    pub async fn state(self) -> Result<Value, String> {
        self.call(json!({"method": "state"})).await
    }
}

/// A question on the person's screen.
pub struct Asked {
    lines: BufReader<OwnedReadHalf>,
    /// The session takes the question back when this is gone.
    _line: OwnedWriteHalf,
}

impl Asked {
    /// What the person says, or `None` when the session ended before.
    pub async fn answer(mut self) -> Option<Answer> {
        let mut line = String::new();
        self.lines.read_line(&mut line).await.ok()?;
        let mut event: Value = serde_json::from_str(&line).ok()?;
        serde_json::from_value(event["answer"].take()).ok()
    }
}

/// Unwraps a response line.
///
/// # Errors
/// The session's error, or that `line` is not a reply.
pub fn result(line: &str) -> Result<Value, String> {
    let mut reply: Value =
        serde_json::from_str(line).map_err(|e| format!("bad reply from derisk: {e}"))?;
    if reply["ok"] == json!(true) {
        Ok(reply["result"].take())
    } else {
        Err(reply["error"]
            .as_str()
            .unwrap_or("derisk refused the request")
            .to_owned())
    }
}

/// How visible an app is, as the Background portal numbers it.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Visibility {
    /// At least one window.
    Running = 1,
    /// Has the keyboard focus.
    Active = 2,
}

/// Each app with a window in a `state` result, at its most visible.
#[must_use]
pub fn apps(state: &Value) -> BTreeMap<String, Visibility> {
    let mut apps = BTreeMap::new();
    for window in state["windows"].as_array().into_iter().flatten() {
        let Some(app) = window["app_id"].as_str().filter(|a| !a.is_empty()) else {
            continue;
        };
        let seen = if window["focused"] == json!(true) {
            Visibility::Active
        } else {
            Visibility::Running
        };
        let entry = apps.entry(app.to_owned()).or_insert(seen);
        *entry = (*entry).max(seen);
    }
    apps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unwraps_results_and_errors() {
        assert_eq!(
            result(r#"{"ok":true,"result":{"path":"/x.png"}}"#).unwrap()["path"],
            "/x.png"
        );
        assert_eq!(
            result(r#"{"ok":false,"error":"no output"}"#).unwrap_err(),
            "no output"
        );
        assert!(result("garbage").is_err());
    }

    #[test]
    fn ranks_each_app_by_its_most_visible_window() {
        let state = json!({"windows": [
            {"app_id": "org.gnome.Maps", "focused": false},
            {"app_id": "org.gnome.Maps", "focused": true},
            {"app_id": "foot", "focused": false},
            {"app_id": "", "focused": false},
        ]});
        let apps = apps(&state);
        assert_eq!(apps["org.gnome.Maps"], Visibility::Active);
        assert_eq!(apps["foot"], Visibility::Running);
        assert_eq!(apps.len(), 2);
    }
}
