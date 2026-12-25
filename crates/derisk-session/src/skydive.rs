//! Skydive in the session: its overlay, what its agent may do, and Stop.

mod agent;
mod feed;
mod person;
mod shot;
#[cfg(test)]
mod tests;
mod tree;

pub(crate) use feed::Layer;
pub(super) use shot::Shot;

use std::sync::mpsc;

use super::Session;
use agent::Process;
use derisk_ipc::ipc::{
    LiveRequest,
    skydive::{
        skydive_microphone_event, skydive_mode_changed_event, skydive_started_event,
        skydive_stopped_event, skydive_user_prompt_event,
    },
};
use derisk_skydive::{OverlayPrimitive, SkydiveAction, SkydiveMode};
use feed::stop_reason_name;
use mcsapi::Geometry;
use mcsapi_compositor::{Command, StopReason};
use serde_json::{Value, json};

impl Session {
    pub(super) fn handle_skydive_live(
        &mut self,
        conn: u64,
        events: &mpsc::Sender<String>,
        request: LiveRequest,
    ) -> Result<Value, String> {
        match request {
            LiveRequest::SkydiveStart { mode } => {
                self.skydive_start(mode);
                Ok(json!({"active": true, "mode": mode}))
            }
            LiveRequest::SkydiveSubscribe => Ok(self.skydive_subscribe(conn, events.clone())),
            LiveRequest::SkydiveStop => {
                self.skydive_stop(StopReason::Api);
                Ok(json!({"active": false}))
            }
            _ if self.skydive_stopped_for(conn) => Err(Self::STOPPED.to_owned()),
            LiveRequest::SkydiveStatus { text, listening } => {
                self.skydive.state.status = text;
                if let Some(listening) = listening {
                    self.skydive.state.mic_listening = listening;
                }
                self.sync_skydive();
                Ok(Value::Null)
            }
            LiveRequest::SkydiveReview { what } => {
                self.skydive.state.review = what;
                self.sync_skydive();
                Ok(Value::Null)
            }
            LiveRequest::OverlaySet { primitives } => {
                let n = primitives.len();
                self.skydive_overlay_set(primitives);
                Ok(json!({"primitives": n}))
            }
            LiveRequest::OverlayClear => {
                self.skydive_overlay_set(Vec::new());
                Ok(json!({"cleared": true}))
            }
            _ => Err("not a Skydive request".to_owned()),
        }
    }

    fn sync_skydive(&mut self) {
        self.skydive.state.output_size = self.output;
        let regions: Vec<Geometry> = self
            .skydive
            .state
            .hit_rects()
            .into_iter()
            .map(|r| Geometry::new((r.x, r.y).into(), (r.w, r.h).into()))
            .collect();
        self.commands.push(Command::SetSkydiveHitRegions(regions));
        self.skydive.feed.store(self.skydive.state.clone());
    }

    /// The output changed size: the pill moves with its bottom edge.
    pub(super) fn skydive_output(&mut self, size: (i32, i32)) {
        self.output = size;
        self.sync_skydive();
    }

    fn skydive_start(&mut self, mode: SkydiveMode) {
        if self.skydive.state.active {
            return self.skydive_action(SkydiveAction::SetMode(mode));
        }
        self.skydive.state.mode = mode;
        self.commands.push(Command::StartSkydive);
    }

    /// Ends Skydive. Its agent is cut off here and now, rather than when the
    /// compositor gets to the command.
    fn skydive_stop(&mut self, reason: StopReason) {
        self.skydive.state.active = false;
        self.skydive.agent.stop();
        self.commands.push(Command::StopSkydive(reason));
    }

    fn skydive_overlay_set(&mut self, primitives: Vec<OverlayPrimitive>) {
        self.skydive.state.output_size = self.output;
        self.skydive.state.set_primitives(primitives);
        self.sync_skydive();
    }

    /// The compositor started Skydive, for the hotkey or a request. Behind
    /// the lock screen it ends again before it has an agent.
    pub(super) fn on_skydive_started(&mut self) {
        if self.lock.is_locked() || self.locked_elsewhere {
            return self.skydive_stop(StopReason::Api);
        }
        let mode = self.skydive.state.mode;
        self.skydive.state.active = true;
        self.skydive.state.status = match Process::start(self.skydive.socket.as_deref()) {
            Ok(process) => {
                self.skydive.agent.process = Some(process);
                "Ask for something".to_owned()
            }
            Err(error) => error,
        };
        self.skydive_cursor();
        self.sync_skydive();
        self.skydive_tell(&skydive_started_event(mode));
    }

    /// The compositor stopped Skydive, whatever asked it to.
    pub(super) fn on_skydive_stopped(&mut self, reason: StopReason) {
        self.skydive.agent.stop();
        self.skydive.taken_over = false;
        let state = &mut self.skydive.state;
        state.active = false;
        state.mic_listening = false;
        state.review = None;
        state.primitives.clear();
        "Stopped".clone_into(&mut state.status);
        self.sync_skydive();
        self.skydive_tell(&skydive_stopped_event(stop_reason_name(reason)));
    }

    fn skydive_cursor(&mut self) {
        let acts = self.skydive.state.mode == SkydiveMode::Act;
        self.commands.push(Command::SetAgentCursor {
            active: self.skydive.state.active && acts,
            x: self.output.0 / 2,
            y: self.output.1 / 2,
            clicking: false,
            label: acts.then(|| "Skydive".to_owned()),
        });
    }

    fn skydive_action(&mut self, action: SkydiveAction) {
        match action {
            SkydiveAction::Stop => self.skydive_stop(StopReason::StopButton),
            SkydiveAction::SetMode(mode) => {
                self.skydive.state.mode = mode;
                self.skydive_cursor();
                self.sync_skydive();
                self.skydive_tell(&skydive_mode_changed_event(mode));
            }
            SkydiveAction::SubmitPrompt { text, source } => {
                self.skydive.state.status.clone_from(&text);
                self.sync_skydive();
                self.skydive_ask(skydive_user_prompt_event(&text, source));
            }
            SkydiveAction::ToggleMic => {
                let listening = !self.skydive.state.mic_listening;
                self.skydive.state.mic_listening = listening;
                self.sync_skydive();
                self.skydive_tell(&skydive_microphone_event(listening));
            }
            SkydiveAction::Review { allowed } => self.skydive_reviewed(allowed),
            SkydiveAction::MovePill(place) => self.skydive_move_pill(place),
            SkydiveAction::DropPill(place) => self.skydive_drop_pill(place),
        }
    }
}
