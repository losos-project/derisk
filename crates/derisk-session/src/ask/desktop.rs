//! The model's side of the session: every call runs between frames.

use std::{
    sync::{Arc, atomic::AtomicBool, mpsc},
    time::{Duration, Instant},
};

use crossbeam_channel::{Receiver, RecvTimeoutError, bounded};
use derisk_actions::{
    action::Action,
    conversation::{StepRef, StepStatus},
};
use derisk_ipc::{
    ipc,
    model::{Desktop, Tool},
};
use mcsapi_compositor::Remote;
use serde_json::Value;

use crate::Session;

/// How long `open_app` waits for the app's window before telling the
/// model it is still starting.
const WINDOW_WAIT: Duration = Duration::from_secs(20);

/// The session, as the model's thread sees it.
pub(super) struct SessionDesktop {
    pub(super) remote: Remote<Session>,
    pub(super) conn: u64,
    pub(super) turn: u64,
    pub(super) answers: Receiver<bool>,
    pub(super) stop: Arc<AtomicBool>,
}

impl SessionDesktop {
    /// Runs `job` on the session and waits for what it returns; `None`
    /// once the session has stopped or is locked, when nothing should run
    /// or be read, as for any agent.
    pub(super) fn call<R: Send + 'static>(
        &self,
        job: impl FnOnce(&mut Session) -> R + Send + 'static,
    ) -> Option<R> {
        let (tx, rx) = bounded(1);
        let queued = self.remote.run(move |session: &mut Session| {
            if session.is_locked() {
                return;
            }
            let _ = tx.send(job(session));
        });
        if !queued {
            return None;
        }
        rx.recv().ok()
    }

    /// Sends `request` over the agent protocol and returns its result.
    pub(super) fn agent(&self, request: &Value) -> Result<String, String> {
        let line = request.to_string();
        let conn = self.conn;
        let (reply, response) = mpsc::channel();
        self.call(move |session| {
            // Nothing this connection registers needs to hear back.
            let (events, _) = mpsc::channel();
            session.agent_line(conn, &line, reply, &events);
        })
        .ok_or_else(locked)?;
        let response: Value = response
            .recv_timeout(Duration::from_secs(30))
            .ok()
            .and_then(|line| serde_json::from_str(&line).ok())
            .ok_or("the desktop did not answer")?;
        if response["ok"] == true {
            Ok(response["result"].to_string())
        } else {
            Err(response["error"]
                .as_str()
                .unwrap_or("the desktop refused")
                .to_owned())
        }
    }

    pub(super) fn set(&self, step: StepRef, status: StepStatus) {
        self.call(move |session| session.shell.conversation.set(step, status));
    }

    /// Waits for the person to allow the step; `None` if they stopped the
    /// request instead.
    pub(super) fn approval(&self) -> Option<bool> {
        loop {
            if self.stopped() {
                return None;
            }
            match self.answers.recv_timeout(Duration::from_millis(200)) {
                Ok(allow) => return Some(allow),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return None,
            }
        }
    }

    /// Opens `app` and waits for a window that wasn't there before.
    pub(super) fn open(&self, app: &str, step: StepRef) -> Result<String, String> {
        let before: Vec<u64> = self
            .call(|session| {
                ipc::state(&session.shell)
                    .windows
                    .iter()
                    .map(|w| w.id)
                    .collect()
            })
            .ok_or_else(locked)?;
        let launch = Action::Launch {
            app: app.to_owned(),
        };
        self.call(move |session| session.model_act(launch, None))
            .ok_or_else(locked)??;
        let started = Instant::now();
        while started.elapsed() < WINDOW_WAIT && !self.stopped() {
            std::thread::sleep(Duration::from_millis(250));
            let before = before.clone();
            let new = self
                .call(move |session| {
                    ipc::state(&session.shell)
                        .windows
                        .into_iter()
                        .find(|w| !before.contains(&w.id))
                        .map(|w| (w.id, w.title))
                })
                .ok_or_else(locked)?;
            if let Some((id, title)) = new {
                self.set(step, StepStatus::Done);
                return Ok(Tool::opened(app, id, &title));
            }
        }
        self.set(step, StepStatus::Done);
        Ok(format!("Started {app}; its window has not opened yet."))
    }
}

pub(super) fn locked() -> String {
    "the session is locked".to_owned()
}
