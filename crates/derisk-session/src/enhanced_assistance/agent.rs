//! Enhanced Assistance's agent: the process that runs it, and what it may do.

use derisk_words::{Words, mark, t};
use std::{
    collections::BTreeMap,
    path::Path,
    process::{Child, Command, Stdio},
    sync::mpsc,
};

use serde_json::{Value, json};

use super::super::Session;

/// Enhanced Assistance's agent, as the session knows it.
#[derive(Default)]
pub(super) struct Agent {
    /// The process the session started, alive only while Enhanced Assistance is.
    pub(super) process: Option<Process>,
    /// The connections that said they are Enhanced Assistance's agent.
    connections: BTreeMap<u64, Standing>,
    /// What the person asked before any was there to hear it.
    unheard: Option<Value>,
}

/// Whether a connection may still be Enhanced Assistance's agent.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Standing {
    /// It is, while Enhanced Assistance runs.
    Trusted,
    /// Enhanced Assistance was stopped since it subscribed. Starting it again does not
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

/// `derisk-agent enhanced-assistance`, killed when this is dropped. Its recorder ends
/// with it, at the first sound nobody reads.
pub(super) struct Process(Child);

impl Process {
    /// Starts the program `DERISK_ENHANCED_ASSISTANCE_AGENT` names, or `derisk-agent`
    /// from beside derisk or the `PATH`, as an agent of the session whose
    /// agent protocol is on `socket`.
    pub(super) fn start(socket: Option<&Path>) -> Result<Self, String> {
        let socket = socket.ok_or(t!(
            "Enhanced Assistance needs derisk's agent protocol, which is off"
        ))?;
        let beside = || {
            std::env::current_exe()
                .ok()
                .map(|exe| exe.with_file_name("derisk-agent"))
                .filter(|path| path.is_file())
        };
        let program = std::env::var_os("DERISK_ENHANCED_ASSISTANCE_AGENT")
            .map(Into::into)
            .or_else(beside)
            .unwrap_or_else(|| "derisk-agent".into());
        Command::new(program)
            .arg("enhanced-assistance")
            .arg("--socket")
            .arg(socket)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .spawn()
            .map(Self)
            .map_err(|error| t!("Enhanced Assistance's agent did not start: %{error}", error))
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

impl Session {
    pub(super) const STOPPED: &str = mark!("Enhanced Assistance was stopped");
    pub(super) const TAKEN_OVER: &str = "the person is using the pointer and the keyboard";

    /// Makes `conn` Enhanced Assistance's agent, and says how things stand.
    pub(super) fn enhanced_assistance_subscribe(
        &mut self,
        conn: u64,
        events: mpsc::Sender<String>,
    ) -> Value {
        self.listeners.insert(conn, events);
        self.enhanced_assistance
            .agent
            .connections
            .insert(conn, Standing::Trusted);
        let (state, prefs) = (
            &self.enhanced_assistance.state,
            &self.enhanced_assistance.prefs,
        );
        json!({
            "active": state.active,
            "mode": state.mode,
            "listening": state.mic_listening,
            "paused": self.enhanced_assistance.taken_over,
            "speed": prefs.speed.as_str(),
            "instructions": prefs.instructions,
            "asked": self.enhanced_assistance.agent.unheard.take(),
        })
    }

    /// Tells Enhanced Assistance's agent `event`.
    pub(super) fn enhanced_assistance_tell(&mut self, event: &Value) {
        let line = event.to_string();
        for conn in self.enhanced_assistance.agent.connections.keys() {
            if let Some(agent) = self.listeners.get(conn) {
                let _ = agent.send(line.clone());
            }
        }
    }

    /// Tells it what the person asked, or keeps that until it is there.
    pub(super) fn enhanced_assistance_ask(&mut self, prompt: Value) {
        self.enhanced_assistance_tell(&prompt);
        let agent = &mut self.enhanced_assistance.agent;
        let heard = agent.connections.values().any(|s| *s == Standing::Trusted);
        agent.unheard = (!heard).then_some(prompt);
    }

    /// Whether `conn` is Enhanced Assistance's agent, going on after Enhanced Assistance stopped.
    pub(super) fn enhanced_assistance_stopped_for(&self, conn: u64) -> bool {
        match self.enhanced_assistance.agent.connections.get(&conn) {
            None => false,
            Some(Standing::Trusted) => !self.enhanced_assistance.state.active,
            Some(Standing::CutOff) => true,
        }
    }

    /// Whether `conn` may click and type now, and why not.
    pub(crate) fn enhanced_assistance_allows_input(&self, conn: u64) -> Result<(), String> {
        if self.enhanced_assistance_stopped_for(conn) {
            return Err(Words::of(Self::STOPPED).to_owned());
        }
        if self.enhanced_assistance.taken_over {
            return Err(Self::TAKEN_OVER.to_owned());
        }
        self.enhanced_assistance
            .state
            .allows_synthetic_input()
            .then_some(())
            .ok_or_else(|| "synthetic input is disabled in guide mode".to_owned())
    }

    /// A connection closed. While Enhanced Assistance runs, its agent should not.
    pub(crate) fn enhanced_assistance_disconnected(&mut self, conn: u64) {
        self.listeners.remove(&conn);
        let standing = self.enhanced_assistance.agent.connections.remove(&conn);
        if standing == Some(Standing::Trusted) && self.enhanced_assistance.state.active {
            self.enhanced_assistance.state.mic_listening = false;
            self.enhanced_assistance.state.review = None;
            t!("Enhanced Assistance's agent stopped working")
                .clone_into(&mut self.enhanced_assistance.state.status);
            self.sync_enhanced_assistance();
        }
    }
}
