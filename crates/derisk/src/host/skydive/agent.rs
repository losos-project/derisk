//! Skydive's agent: the process that runs it, and what it may do.

use std::{
    collections::BTreeMap,
    path::Path,
    process::{Child, Command, Stdio},
    sync::mpsc,
};

use serde_json::{Value, json};

use super::super::Session;

/// Skydive's agent, as the session knows it.
#[derive(Default)]
pub(super) struct Agent {
    /// The process the session started, alive only while Skydive is.
    pub(super) process: Option<Process>,
    /// The connections that said they are Skydive's agent.
    connections: BTreeMap<u64, Standing>,
    /// What the person asked before any was there to hear it.
    unheard: Option<Value>,
}

/// Whether a connection may still be Skydive's agent.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Standing {
    /// It is, while Skydive runs.
    Trusted,
    /// Skydive was stopped since it subscribed. Starting it again does not
    /// let what was stopped go on.
    CutOff,
}

impl Agent {
    /// Kills it, whatever it is in the middle of, and cuts off any other.
    pub(super) fn stop(&mut self) {
        self.process = None;
        self.unheard = None;
        for standing in self.connections.values_mut() {
            *standing = Standing::CutOff;
        }
    }
}

/// `derisk-agent skydive`, killed when this is dropped. Its recorder ends
/// with it, at the first sound nobody reads.
pub(super) struct Process(Child);

impl Process {
    /// Starts the program `DERISK_SKYDIVE_AGENT` names, or `derisk-agent`
    /// from beside derisk or the `PATH`, as an agent of the session whose
    /// agent protocol is on `socket`.
    pub(super) fn start(socket: Option<&Path>) -> Result<Self, String> {
        let socket = socket.ok_or("Skydive needs derisk's agent protocol, which is off")?;
        let beside = || {
            std::env::current_exe()
                .ok()
                .map(|exe| exe.with_file_name("derisk-agent"))
                .filter(|path| path.is_file())
        };
        let program = std::env::var_os("DERISK_SKYDIVE_AGENT")
            .map(Into::into)
            .or_else(beside)
            .unwrap_or_else(|| "derisk-agent".into());
        Command::new(program)
            .arg("skydive")
            .arg("--socket")
            .arg(socket)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .spawn()
            .map(Self)
            .map_err(|error| format!("Skydive's agent did not start: {error}"))
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

impl Session {
    pub(super) const STOPPED: &str = "Skydive was stopped";
    pub(super) const TAKEN_OVER: &str = "the person is using the pointer and the keyboard";

    /// Makes `conn` Skydive's agent, and says how things stand.
    pub(super) fn skydive_subscribe(&mut self, conn: u64, events: mpsc::Sender<String>) -> Value {
        self.listeners.insert(conn, events);
        self.skydive
            .agent
            .connections
            .insert(conn, Standing::Trusted);
        let (state, prefs) = (&self.skydive.state, &self.skydive.prefs);
        json!({
            "active": state.active,
            "mode": state.mode,
            "listening": state.mic_listening,
            "paused": self.skydive.taken_over,
            "speed": prefs.speed.as_str(),
            "instructions": prefs.instructions,
            "asked": self.skydive.agent.unheard.take(),
        })
    }

    /// Tells Skydive's agent `event`.
    pub(super) fn skydive_tell(&mut self, event: &Value) {
        let line = event.to_string();
        for conn in self.skydive.agent.connections.keys() {
            if let Some(agent) = self.listeners.get(conn) {
                let _ = agent.send(line.clone());
            }
        }
    }

    /// Tells it what the person asked, or keeps that until it is there.
    pub(super) fn skydive_ask(&mut self, prompt: Value) {
        self.skydive_tell(&prompt);
        let agent = &mut self.skydive.agent;
        let heard = agent.connections.values().any(|s| *s == Standing::Trusted);
        agent.unheard = (!heard).then_some(prompt);
    }

    /// Whether `conn` is Skydive's agent, going on after Skydive stopped.
    pub(super) fn skydive_stopped_for(&self, conn: u64) -> bool {
        match self.skydive.agent.connections.get(&conn) {
            None => false,
            Some(Standing::Trusted) => !self.skydive.state.active,
            Some(Standing::CutOff) => true,
        }
    }

    /// Whether `conn` may click and type now, and why not.
    pub(in crate::host) fn skydive_allows_input(&self, conn: u64) -> Result<(), String> {
        if self.skydive_stopped_for(conn) {
            return Err(Self::STOPPED.to_owned());
        }
        if self.skydive.taken_over {
            return Err(Self::TAKEN_OVER.to_owned());
        }
        self.skydive
            .state
            .allows_synthetic_input()
            .then_some(())
            .ok_or_else(|| "synthetic input is disabled in guide mode".to_owned())
    }

    /// A connection closed. While Skydive runs, its agent should not.
    pub(in crate::host) fn skydive_disconnected(&mut self, conn: u64) {
        self.listeners.remove(&conn);
        let standing = self.skydive.agent.connections.remove(&conn);
        if standing == Some(Standing::Trusted) && self.skydive.state.active {
            self.skydive.state.mic_listening = false;
            self.skydive.state.review = None;
            "Skydive's agent stopped working".clone_into(&mut self.skydive.state.status);
            self.sync_skydive();
        }
    }
}
