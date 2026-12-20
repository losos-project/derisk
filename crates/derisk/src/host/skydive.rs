//! Skydive overlay session integration for the derisk compositor host.

mod feed;

pub(crate) use feed::Layer;
use feed::stop_reason_name;

use super::Session;
use crate::ipc::{
    LiveRequest, skydive_mode_changed_event, skydive_started_event, skydive_stopped_event,
    skydive_user_prompt_event,
};
use derisk_skydive::{OverlayPrimitive, SkydiveAction, SkydiveMode};
use mcsapi::Geometry;
use mcsapi_compositor::{Command, StopReason};
use serde_json::{Value, json};

impl Session {
    /// When screenshots are redacted the accessibility tree is asked for
    /// first, in the same frame, for where the password fields are.
    pub(super) fn capture(&mut self) -> u64 {
        if self.settings.current().privacy.redact_screenshots {
            self.requests += 1;
            let tree = self.requests;
            self.commands.push(Command::Describe(tree));
            self.redact_trees.insert(tree, tree + 1);
            self.redact_hints.insert(tree + 1, Vec::new());
        }
        self.requests += 1;
        self.commands.push(Command::Capture(self.requests));
        self.requests
    }

    pub(super) fn handle_skydive_live(
        &mut self,
        request: LiveRequest,
    ) -> Option<serde_json::Value> {
        match request {
            LiveRequest::SkydiveStart { mode } => {
                self.skydive_start(mode);
                Some(json!({"active": true, "mode": mode}))
            }
            LiveRequest::SkydiveStop => {
                self.skydive_stop();
                Some(json!({"active": false}))
            }
            LiveRequest::OverlaySet { primitives } => {
                let n = primitives.len();
                self.skydive_overlay_set(primitives);
                Some(json!({"primitives": n}))
            }
            LiveRequest::OverlayClear => {
                self.skydive_overlay_clear();
                Some(json!({"cleared": true}))
            }
            _ => None,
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

    pub(super) fn skydive_broadcast(&mut self, event: Value) {
        let line = event.to_string();
        self.listeners.retain(|_, tx| tx.send(line.clone()).is_ok());
    }

    pub(super) fn skydive_allows_input(&self) -> bool {
        self.skydive.state.allows_synthetic_input()
    }

    pub(super) fn skydive_capture(&mut self, exclude_overlay: Option<bool>) -> u64 {
        let exclude = exclude_overlay.unwrap_or(self.skydive.state.active);
        if self.settings.current().privacy.redact_screenshots {
            self.requests += 1;
            let tree = self.requests;
            self.commands.push(Command::Describe(tree));
            self.redact_trees.insert(tree, tree + 1);
            self.redact_hints.insert(tree + 1, Vec::new());
        }
        self.requests += 1;
        self.commands.push(Command::CaptureWith {
            id: self.requests,
            exclude_overlay: exclude,
        });
        self.requests
    }

    pub(super) fn skydive_start(&mut self, mode: SkydiveMode) {
        self.skydive.state.active = true;
        self.skydive.state.mode = mode;
        self.skydive.state.status = match mode {
            SkydiveMode::Act => "Active",
            SkydiveMode::Guide => "Guide mode",
        }
        .to_owned();
        self.commands.push(Command::StartSkydive);
        self.commands.push(Command::SetAgentCursor {
            active: mode == SkydiveMode::Act,
            x: self.output.0 / 2,
            y: self.output.1 / 2,
            clicking: false,
            label: (mode == SkydiveMode::Act).then(|| "Skydive".to_owned()),
        });
        self.sync_skydive();
        self.skydive_broadcast(skydive_started_event(mode));
    }

    pub(super) fn skydive_stop(&mut self) {
        self.commands.push(Command::StopSkydive(StopReason::Api));
    }

    pub(super) fn skydive_overlay_set(&mut self, primitives: Vec<OverlayPrimitive>) {
        self.skydive.state.output_size = self.output;
        self.skydive.state.set_primitives(primitives);
        self.sync_skydive();
    }

    pub(super) fn skydive_overlay_clear(&mut self) {
        self.skydive.state.primitives.clear();
        self.sync_skydive();
    }

    pub(super) fn on_skydive_started(&mut self) {
        if !self.skydive.state.active {
            self.skydive.state.active = true;
            self.sync_skydive();
            self.skydive_broadcast(skydive_started_event(self.skydive.state.mode));
        }
    }

    pub(super) fn on_skydive_stopped(&mut self, reason: StopReason) {
        self.skydive.state.active = false;
        self.skydive.state.mic_listening = false;
        self.skydive.state.primitives.clear();
        self.skydive.state.status = "Stopped".to_owned();
        self.sync_skydive();
        self.skydive_broadcast(skydive_stopped_event(stop_reason_name(reason)));
    }

    fn skydive_action(&mut self, action: SkydiveAction) {
        match action {
            SkydiveAction::Stop => self
                .commands
                .push(Command::StopSkydive(StopReason::StopButton)),
            SkydiveAction::SetMode(mode) => {
                self.skydive.state.mode = mode;
                self.commands.push(Command::SetAgentCursor {
                    active: self.skydive.state.active && mode == SkydiveMode::Act,
                    x: self.output.0 / 2,
                    y: self.output.1 / 2,
                    clicking: false,
                    label: (mode == SkydiveMode::Act).then(|| "Skydive".to_owned()),
                });
                self.sync_skydive();
                self.skydive_broadcast(skydive_mode_changed_event(mode));
            }
            SkydiveAction::SubmitPrompt { text, source } => {
                self.skydive.state.status = text.clone();
                self.sync_skydive();
                self.skydive_broadcast(skydive_user_prompt_event(&text, source));
            }
            SkydiveAction::ToggleMic => {
                self.skydive.state.mic_listening = !self.skydive.state.mic_listening;
                self.sync_skydive();
            }
        }
    }
}
