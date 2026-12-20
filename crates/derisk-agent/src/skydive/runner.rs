//! Real-time observe -> annotate -> act loop with Guide-mode enforcement,
//! mid-session prompt interruption, and immediate Stop-event halting.

use derisk_skydive::SkydiveMode;

use crate::skydive::{
    LoopConfig, LoopOutcome,
    events::SkydiveEvent,
    ipc::DesktopClient,
    parse::compact_tree_summary,
    protocol::SkydiveStep,
    vlm::{Observation, VlmClient},
};

enum EventControl {
    Continue,
    Interrupted,
    Stopped(String),
}

/// Drives the local VLM observe -> annotate -> act loop against `derisk`.
pub struct SkydiveRunner<D, V> {
    desktop: D,
    vlm: V,
    config: LoopConfig,
    mode: SkydiveMode,
    goal: String,
    history: Vec<String>,
}

impl<D: DesktopClient, V: VlmClient> SkydiveRunner<D, V> {
    /// Creates a new runner with `desktop`, `vlm`, and `config`.
    #[must_use]
    pub fn new(desktop: D, vlm: V, config: LoopConfig) -> Self {
        let mode = config.mode;
        Self {
            desktop,
            vlm,
            config,
            mode,
            goal: String::new(),
            history: Vec::new(),
        }
    }

    /// Runs the Skydive loop for `initial_goal` until completion, stop, or cap.
    pub fn run(&mut self, initial_goal: impl Into<String>) -> Result<LoopOutcome, String> {
        self.goal = initial_goal.into();
        self.history.clear();
        self.desktop.skydive_start(self.mode)?;

        for iteration in 0..self.config.max_steps {
            if let EventControl::Stopped(reason) = self.handle_events()? {
                return Ok(LoopOutcome::Stopped {
                    reason,
                    steps: iteration,
                });
            }

            let frame = self.desktop.screenshot_clean()?;
            let tree = self.desktop.tree()?;
            let obs = Observation {
                screenshot_png_base64: frame.png_base64,
                width: frame.width,
                height: frame.height,
                tree_summary: compact_tree_summary(&tree, self.config.max_tree_nodes),
                mode: self.mode,
                goal: self.goal.clone(),
                history: self.history.clone(),
            };

            let steps = self.vlm.next_steps(&obs)?;
            match self.handle_events()? {
                EventControl::Stopped(reason) => {
                    return Ok(LoopOutcome::Stopped {
                        reason,
                        steps: iteration,
                    });
                }
                EventControl::Interrupted => continue,
                EventControl::Continue => {}
            }

            for step in steps {
                match self.handle_events()? {
                    EventControl::Stopped(reason) => {
                        return Ok(LoopOutcome::Stopped {
                            reason,
                            steps: iteration + 1,
                        });
                    }
                    EventControl::Interrupted => break,
                    EventControl::Continue => {}
                }
                if let Some(summary) = self.execute_step(step)? {
                    return Ok(LoopOutcome::Completed {
                        summary,
                        steps: iteration + 1,
                    });
                }
            }
        }

        Ok(LoopOutcome::MaxSteps {
            steps: self.config.max_steps,
        })
    }

    fn handle_events(&mut self) -> Result<EventControl, String> {
        let mut interrupted = false;
        for event in self.desktop.poll_events() {
            match event {
                SkydiveEvent::Stopped { reason } => {
                    let _ = self.desktop.overlay_clear();
                    return Ok(EventControl::Stopped(reason));
                }
                SkydiveEvent::UserPrompt { text, .. } => {
                    self.goal = text;
                    self.history
                        .push(format!("user interrupted -> {}", self.goal));
                    let _ = self.desktop.overlay_clear();
                    interrupted = true;
                }
                SkydiveEvent::ModeChanged { mode } => {
                    self.mode = mode;
                    self.history.push(format!("mode -> {mode:?}"));
                }
                SkydiveEvent::Started { mode } => self.mode = mode,
            }
        }
        Ok(if interrupted {
            EventControl::Interrupted
        } else {
            EventControl::Continue
        })
    }

    fn execute_step(&mut self, step: SkydiveStep) -> Result<Option<String>, String> {
        if self.mode == SkydiveMode::Guide && step.is_synthetic_input() {
            if self.config.guide_converts_input
                && let Some(annotation) = step.to_guide_annotation()
            {
                self.desktop.overlay_set(vec![annotation])?;
                self.history
                    .push("guide: converted input to annotation".into());
            } else {
                self.history.push("guide: blocked synthetic input".into());
            }
            return Ok(None);
        }
        match step {
            SkydiveStep::OverlaySet { primitives, status } => {
                self.desktop.overlay_set(primitives)?;
                self.history.push(format!(
                    "overlay_set: {}",
                    status.as_deref().unwrap_or("updated")
                ));
            }
            SkydiveStep::OverlayClear => {
                self.desktop.overlay_clear()?;
                self.history.push("overlay_clear".into());
            }
            SkydiveStep::Act {
                element,
                action,
                value,
                ..
            } => {
                self.desktop.act(element, &action, value.as_deref())?;
                self.history.push(format!("act #{element} {action}"));
            }
            SkydiveStep::Done { summary, card } => {
                if let Some(primitive) = card {
                    self.desktop.overlay_set(vec![primitive])?;
                }
                return Ok(Some(summary));
            }
            other => {
                if let Some(events) = other.to_ipc_input_events() {
                    self.desktop.input(events)?;
                    self.history.push(format!("input: {other:?}"));
                }
            }
        }
        Ok(None)
    }

    /// Returns the underlying desktop client.
    #[must_use]
    pub fn desktop(&self) -> &D {
        &self.desktop
    }
}
