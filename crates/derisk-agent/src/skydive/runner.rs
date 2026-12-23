//! The loop: look, ask the model, act, until it is done or stopped.

mod step;

use derisk_skydive::SkydiveMode;

use crate::skydive::{
    LoopConfig, LoopOutcome,
    desktop::{DesktopClient, DesktopError},
    events::SkydiveEvent,
    parse::compact_tree_summary,
    protocol::SkydiveStep,
    screen::Screen,
    vlm::{Observation, VlmClient},
};

enum EventControl {
    Continue,
    Interrupted,
    Stopped(String),
}

/// Drives the local VLM observe -> annotate -> act loop against `derisk`,
/// where Skydive is already running.
pub struct SkydiveRunner<'a, D, V> {
    desktop: &'a D,
    vlm: V,
    config: LoopConfig,
    mode: SkydiveMode,
    goal: String,
    history: Vec<String>,
}

impl<'a, D: DesktopClient, V: VlmClient> SkydiveRunner<'a, D, V> {
    /// Creates a new runner with `desktop`, `vlm`, and `config`.
    #[must_use]
    pub fn new(desktop: &'a D, vlm: V, config: LoopConfig) -> Self {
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

    /// The mode the person last picked.
    #[must_use]
    pub fn mode(&self) -> SkydiveMode {
        self.mode
    }

    /// Runs the Skydive loop for `initial_goal` until completion, stop, or cap.
    pub fn run(&mut self, initial_goal: impl Into<String>) -> Result<LoopOutcome, String> {
        self.goal = initial_goal.into();
        self.history.clear();
        self.desktop.overlay_clear()?;
        self.vlm.prepare(&|how| {
            let _ = self.desktop.status(how, None);
        })?;
        for iteration in 0..self.config.max_steps {
            if let EventControl::Stopped(reason) = self.handle_events() {
                return Ok(LoopOutcome::Stopped {
                    reason,
                    steps: iteration,
                });
            }
            let seen = self.observe()?;
            self.desktop.status("Thinking…", None)?;
            let steps = self.vlm.next_steps(&seen)?;
            match self.handle_events() {
                EventControl::Stopped(reason) => {
                    return Ok(LoopOutcome::Stopped {
                        reason,
                        steps: iteration,
                    });
                }
                EventControl::Interrupted => continue,
                EventControl::Continue => {}
            }
            if let Some(outcome) = self.carry_out(steps, iteration + 1)? {
                return Ok(outcome);
            }
        }
        Ok(LoopOutcome::MaxSteps {
            steps: self.config.max_steps,
        })
    }

    fn observe(&self) -> Result<Observation, DesktopError> {
        let frame = self.desktop.screenshot_clean()?;
        let tree = self.desktop.tree()?;
        let screen = Screen::of(&frame);
        Ok(Observation {
            screenshot_png_base64: frame.png_base64,
            width: frame.width,
            height: frame.height,
            tree_summary: compact_tree_summary(&tree, self.config.max_tree_nodes, screen),
            mode: self.mode,
            goal: self.goal.clone(),
            history: self.history.clone(),
        })
    }

    /// Takes the steps of one reply, until one ends the run or the person
    /// says something else.
    fn carry_out(
        &mut self,
        plan: Vec<SkydiveStep>,
        steps: usize,
    ) -> Result<Option<LoopOutcome>, DesktopError> {
        let mut shown = Vec::new();
        for step in plan {
            match self.handle_events() {
                EventControl::Stopped(reason) => {
                    return Ok(Some(LoopOutcome::Stopped { reason, steps }));
                }
                EventControl::Interrupted => return Ok(None),
                EventControl::Continue => {}
            }
            let said = step.said();
            self.desktop.status(&said, None)?;
            let ends = matches!(step, SkydiveStep::Done { .. });
            // What the desktop refuses, the model hears of and works around.
            match self.execute_step(step, &mut shown) {
                Err(DesktopError::Refused(why)) => {
                    self.history.push(format!("{said}: refused, {why}"));
                }
                done => {
                    let how = done?;
                    self.history.push(format!("{said}{how}"));
                }
            }
            if ends {
                return Ok(Some(LoopOutcome::Completed {
                    summary: said,
                    steps,
                }));
            }
        }
        Ok(None)
    }

    fn handle_events(&mut self) -> EventControl {
        let mut control = EventControl::Continue;
        for event in self.desktop.poll_events() {
            match event {
                SkydiveEvent::Stopped { reason } => return EventControl::Stopped(reason),
                SkydiveEvent::UserPrompt { text, .. } => {
                    self.goal = text;
                    self.history.push(format!(
                        "The person asked for something else: {}",
                        self.goal
                    ));
                    let _ = self.desktop.overlay_clear();
                    control = EventControl::Interrupted;
                }
                SkydiveEvent::ModeChanged { mode } => {
                    self.mode = mode;
                    self.history.push(format!("mode -> {mode:?}"));
                }
                SkydiveEvent::Started { mode } => self.mode = mode,
                SkydiveEvent::MicrophoneFailed { message } => {
                    let _ = self.desktop.status(&message, Some(false));
                }
                SkydiveEvent::Microphone { .. } => {}
            }
        }
        control
    }
}
