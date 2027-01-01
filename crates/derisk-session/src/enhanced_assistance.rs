//! Enhanced Assistance in the session: its overlay, what its agent may do, and Stop.

mod agent;
mod feed;
mod person;
mod shot;
#[cfg(test)]
mod tests;
mod tree;

use derisk_words::{Words, t};
pub(crate) use feed::Layer;
pub(super) use shot::Shot;

use std::sync::mpsc;

use super::Session;
use agent::Process;
use derisk_enhanced_assistance::{
    EnhancedAssistanceAction, EnhancedAssistanceMode, OverlayPrimitive,
};
use derisk_ipc::ipc::{
    LiveRequest,
    enhanced_assistance::{
        enhanced_assistance_microphone_event, enhanced_assistance_mode_changed_event,
        enhanced_assistance_started_event, enhanced_assistance_stopped_event,
        enhanced_assistance_user_prompt_event,
    },
};
use feed::stop_reason_name;
use mcsapi::Geometry;
use mcsapi_compositor::{Command, StopReason};
use serde_json::{Value, json};

impl Session {
    pub(super) fn handle_enhanced_assistance_live(
        &mut self,
        conn: u64,
        events: &mpsc::Sender<String>,
        request: LiveRequest,
    ) -> Result<Value, String> {
        match request {
            LiveRequest::EnhancedAssistanceStart { mode } => {
                self.enhanced_assistance_start(mode);
                Ok(json!({"active": true, "mode": mode}))
            }
            LiveRequest::EnhancedAssistanceSubscribe => {
                Ok(self.enhanced_assistance_subscribe(conn, events.clone()))
            }
            LiveRequest::EnhancedAssistanceStop => {
                self.enhanced_assistance_stop(StopReason::Api);
                Ok(json!({"active": false}))
            }
            _ if self.enhanced_assistance_stopped_for(conn) => {
                Err(Words::of(Self::STOPPED).to_owned())
            }
            LiveRequest::EnhancedAssistanceStatus { text, listening } => {
                self.enhanced_assistance.state.status = text;
                if let Some(listening) = listening {
                    self.enhanced_assistance.state.mic_listening = listening;
                }
                self.sync_enhanced_assistance();
                Ok(Value::Null)
            }
            LiveRequest::EnhancedAssistanceReview { what } => {
                self.enhanced_assistance.state.review = what;
                self.sync_enhanced_assistance();
                Ok(Value::Null)
            }
            LiveRequest::OverlaySet { primitives } => {
                let n = primitives.len();
                self.enhanced_assistance_overlay_set(primitives);
                Ok(json!({"primitives": n}))
            }
            LiveRequest::OverlayClear => {
                self.enhanced_assistance_overlay_set(Vec::new());
                Ok(json!({"cleared": true}))
            }
            _ => Err("not an Enhanced Assistance request".to_owned()),
        }
    }

    fn sync_enhanced_assistance(&mut self) {
        self.enhanced_assistance.state.output_size = self.output;
        let regions: Vec<Geometry> = self
            .enhanced_assistance
            .state
            .hit_rects()
            .into_iter()
            .map(|r| Geometry::new((r.x, r.y).into(), (r.w, r.h).into()))
            .collect();
        self.commands
            .push(Command::SetEnhancedAssistanceHitRegions(regions));
        self.enhanced_assistance
            .feed
            .store(self.enhanced_assistance.state.clone());
    }

    /// The output changed size: the pill moves with its bottom edge.
    pub(super) fn enhanced_assistance_output(&mut self, size: (i32, i32)) {
        self.output = size;
        self.sync_enhanced_assistance();
    }

    fn enhanced_assistance_start(&mut self, mode: EnhancedAssistanceMode) {
        if self.enhanced_assistance.state.active {
            return self.enhanced_assistance_action(EnhancedAssistanceAction::SetMode(mode));
        }
        self.enhanced_assistance.state.mode = mode;
        self.commands.push(Command::StartEnhancedAssistance);
    }

    /// Ends Enhanced Assistance. Its agent is cut off here and now, rather than when the
    /// compositor gets to the command.
    fn enhanced_assistance_stop(&mut self, reason: StopReason) {
        self.enhanced_assistance.state.active = false;
        self.enhanced_assistance.agent.stop();
        self.commands.push(Command::StopEnhancedAssistance(reason));
    }

    fn enhanced_assistance_overlay_set(&mut self, primitives: Vec<OverlayPrimitive>) {
        self.enhanced_assistance.state.output_size = self.output;
        self.enhanced_assistance.state.set_primitives(primitives);
        self.sync_enhanced_assistance();
    }

    /// The compositor started Enhanced Assistance, for the hotkey or a request. Behind
    /// the lock screen it ends again before it has an agent.
    pub(super) fn on_enhanced_assistance_started(&mut self) {
        if self.lock.is_locked() || self.locked_elsewhere {
            return self.enhanced_assistance_stop(StopReason::Api);
        }
        let mode = self.enhanced_assistance.state.mode;
        self.enhanced_assistance.state.active = true;
        self.enhanced_assistance.state.status =
            match Process::start(self.enhanced_assistance.socket.as_deref()) {
                Ok(process) => {
                    self.enhanced_assistance.agent.process = Some(process);
                    t!("Ask for something").to_owned()
                }
                Err(error) => error,
            };
        self.enhanced_assistance_cursor();
        self.sync_enhanced_assistance();
        self.enhanced_assistance_tell(&enhanced_assistance_started_event(mode));
    }

    /// The compositor stopped Enhanced Assistance, whatever asked it to.
    pub(super) fn on_enhanced_assistance_stopped(&mut self, reason: StopReason) {
        self.enhanced_assistance.agent.stop();
        self.enhanced_assistance.taken_over = false;
        let state = &mut self.enhanced_assistance.state;
        state.active = false;
        state.mic_listening = false;
        state.review = None;
        state.primitives.clear();
        t!("Stopped").clone_into(&mut state.status);
        self.sync_enhanced_assistance();
        self.enhanced_assistance_tell(&enhanced_assistance_stopped_event(stop_reason_name(reason)));
    }

    fn enhanced_assistance_cursor(&mut self) {
        let acts = self.enhanced_assistance.state.mode == EnhancedAssistanceMode::Act;
        self.commands.push(Command::SetAgentCursor {
            active: self.enhanced_assistance.state.active && acts,
            x: self.output.0 / 2,
            y: self.output.1 / 2,
            clicking: false,
            label: acts.then(|| t!("Enhanced Assistance").to_owned()),
        });
    }

    fn enhanced_assistance_action(&mut self, action: EnhancedAssistanceAction) {
        match action {
            EnhancedAssistanceAction::Stop => self.enhanced_assistance_stop(StopReason::StopButton),
            EnhancedAssistanceAction::SetMode(mode) => {
                self.enhanced_assistance.state.mode = mode;
                self.enhanced_assistance_cursor();
                self.sync_enhanced_assistance();
                self.enhanced_assistance_tell(&enhanced_assistance_mode_changed_event(mode));
            }
            EnhancedAssistanceAction::SubmitPrompt { text, source } => {
                self.enhanced_assistance.state.status.clone_from(&text);
                self.sync_enhanced_assistance();
                self.enhanced_assistance_ask(enhanced_assistance_user_prompt_event(&text, source));
            }
            EnhancedAssistanceAction::ToggleMic => {
                let listening = !self.enhanced_assistance.state.mic_listening;
                self.enhanced_assistance.state.mic_listening = listening;
                self.sync_enhanced_assistance();
                self.enhanced_assistance_tell(&enhanced_assistance_microphone_event(listening));
            }
            EnhancedAssistanceAction::Review { allowed } => {
                self.enhanced_assistance_reviewed(allowed);
            }
            EnhancedAssistanceAction::MovePill(place) => self.enhanced_assistance_move_pill(place),
            EnhancedAssistanceAction::DropPill(place) => self.enhanced_assistance_drop_pill(place),
        }
    }
}
