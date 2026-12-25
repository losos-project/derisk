//! Runs one chat turn through Claude Code (`claude -p`), with the Agent's MCP
//! server attached, and turns its `stream-json` output into transcript entries.

// A turn runs on a thread of its own, never on the UI thread.

mod command;
mod stream;

use std::{
    io::{BufRead as _, BufReader},
    process::{Child, Stdio},
    sync::mpsc,
};

use chrono::Utc;
use miette::{Context as _, IntoDiagnostic as _, Result};

pub use command::command;
pub use stream::parse_line;

use crate::store::{Chat, Entry, Project, Role, Store};

/// What a running turn reports.
#[derive(Debug)]
pub enum AgentEvent {
    /// Claude Code started: its session ID and each MCP server's status.
    Started {
        session_id: String,
        servers: Vec<(String, String)>,
    },
    Entry(Entry),
    /// The process exited; the turn is over.
    Finished {
        error: Option<String>,
    },
}

pub struct Turn {
    child: Child,
    pub events: mpsc::Receiver<AgentEvent>,
}

impl Turn {
    /// Stops the turn early. Claude Code saves the session up to here, so the
    /// next turn resumes it.
    pub fn stop(&mut self) {
        if let Err(error) = self.child.kill() {
            tracing::debug!("agent already exited: {error}");
        }
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        self.stop();
        self.child.wait().ok();
    }
}

/// Starts a turn; events arrive on [`Turn::events`] and `notify` runs after
/// each, so a window can repaint.
///
/// # Errors
/// When Claude Code cannot be started or its skills cannot be written.
pub fn start(
    project: &Project,
    chat: &Chat,
    prompt: &str,
    store: &Store,
    notify: impl Fn() + Send + 'static,
) -> Result<Turn> {
    let mut child = command(project, chat, prompt, store)?
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .into_diagnostic()
        .with_context(|| {
            format!(
                "starting {}; install Claude Code or set DERISK_AGENT_CLAUDE",
                command::claude_program().display()
            )
        })?;
    let stdout = child.stdout.take().context("no stdout")?;
    let stderr = child.stderr.take().context("no stderr")?;
    let (sender, events) = mpsc::channel();
    let stderr_tail = std::thread::spawn(move || {
        let mut tail = Vec::new();
        for line in BufReader::new(stderr)
            .lines()
            .map_while(std::result::Result::ok)
        {
            tail.push(line);
            if tail.len() > 20 {
                tail.remove(0);
            }
        }
        tail.join("\n")
    });
    std::thread::spawn(move || {
        let mut saw_result = false;
        for line in BufReader::new(stdout)
            .lines()
            .map_while(std::result::Result::ok)
        {
            for event in parse_line(&line) {
                if matches!(&event, AgentEvent::Entry(entry) if entry.role == Role::Status) {
                    saw_result = true;
                }
                if sender.send(event).is_err() {
                    return;
                }
                notify();
            }
        }
        let stderr = stderr_tail.join().unwrap_or_default();
        let error = (!saw_result).then(|| {
            if stderr.trim().is_empty() {
                "Claude Code exited before finishing the turn".to_owned()
            } else {
                stderr
            }
        });
        sender.send(AgentEvent::Finished { error }).ok();
        notify();
    });
    Ok(Turn { child, events })
}

/// Runs a whole turn on the calling thread, saving the chat as it goes. Used by
/// routines, which have no window.
///
/// # Errors
/// When the turn cannot be started or the chat cannot be saved.
pub fn run_to_end(store: &Store, project: &Project, chat: &mut Chat, prompt: &str) -> Result<()> {
    chat.entries.push(Entry {
        role: Role::User,
        text: prompt.to_owned(),
        at: Utc::now(),
    });
    store.save_chat(chat)?;
    let turn = start(project, chat, prompt, store, || {})?;
    for event in &turn.events {
        match event {
            AgentEvent::Started { session_id, .. } => chat.session_id = Some(session_id),
            AgentEvent::Entry(entry) => chat.entries.push(entry),
            AgentEvent::Finished { error } => {
                if let Some(error) = error {
                    chat.entries.push(Entry {
                        role: Role::Error,
                        text: error,
                        at: Utc::now(),
                    });
                }
                break;
            }
        }
        chat.updated = Utc::now();
        store.save_chat(chat)?;
    }
    chat.updated = Utc::now();
    store.save_chat(chat)
}
