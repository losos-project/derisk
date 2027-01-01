//! The loop: look, ask the model, act, until it is done or stopped.

mod approach;
mod hear;
mod step;

use derisk_words::t;
use std::time::{Duration, Instant};

use derisk_enhanced_assistance::{EnhancedAssistanceMode, OverlayPrimitive};
use serde_json::Value;

use crate::{
    LoopConfig, LoopOutcome,
    desktop::{DesktopClient, DesktopError},
    events::ScreenshotFrame,
    film::Film,
    parse::compact_tree_summary,
    protocol::EnhancedAssistanceStep,
    screen::Screen,
    thought::Next,
    vlm::{Observation, VlmClient},
};

/// Why the loop does not go on with what it is at.
enum Halt {
    /// Enhanced Assistance was stopped.
    Stopped(String),
    /// Things are no longer as the model saw them.
    LookAgain,
    /// The desktop did not do this one thing.
    Refused(String),
    /// It cannot go on.
    Failed(String),
}

impl From<DesktopError> for Halt {
    fn from(error: DesktopError) -> Self {
        match error {
            DesktopError::Refused(why) => Self::Refused(why),
            DesktopError::Gone(why) => Self::Failed(why),
        }
    }
}

/// Drives the local VLM observe -> annotate -> act loop against `derisk`,
/// where Enhanced Assistance is already running.
pub struct EnhancedAssistanceRunner<'a, D, V> {
    desktop: &'a D,
    vlm: V,
    config: LoopConfig,
    goal: String,
    history: Vec<String>,
    film: Film,
    /// Whether the person has the pointer and the keyboard.
    paused: bool,
    /// Whether they had since the last look.
    touched: bool,
    /// What they said to the last question.
    answer: Option<bool>,
    /// Where the pointer is, unless they moved it.
    pointer: Option<(i32, i32)>,
    /// What was typed since the last Enter.
    typed: String,
    /// Looks left before it gives up.
    looks: usize,
}

/// One reply of the model, as far as it was carried out.
struct Reply {
    /// The elements that were on the screen the model saw.
    seen: Value,
    /// What guide mode drew for the steps so far.
    shown: Vec<OverlayPrimitive>,
    /// Whether nothing of it was done yet.
    fresh: bool,
}

impl<'a, D: DesktopClient, V: VlmClient> EnhancedAssistanceRunner<'a, D, V> {
    /// How long it waits at once before it hears what the person did.
    const TICK: Duration = Duration::from_millis(40);

    /// Creates a new runner with `desktop`, `vlm`, and `config`.
    #[must_use]
    pub fn new(desktop: &'a D, vlm: V, config: LoopConfig) -> Self {
        Self {
            desktop,
            vlm,
            paused: config.paused,
            config,
            goal: String::new(),
            history: Vec::new(),
            film: Film::default(),
            touched: false,
            answer: None,
            pointer: None,
            typed: String::new(),
            looks: 0,
        }
    }

    /// The mode the person last picked.
    #[must_use]
    pub fn mode(&self) -> EnhancedAssistanceMode {
        self.config.mode
    }

    /// Runs the Enhanced Assistance loop for `initial_goal` until completion, stop, or cap.
    ///
    /// # Errors
    /// When the model or the desktop fails.
    pub fn run(&mut self, initial_goal: impl Into<String>) -> Result<LoopOutcome, String> {
        self.goal = initial_goal.into();
        self.history.clear();
        self.typed.clear();
        self.desktop.overlay_clear()?;
        let desktop = self.desktop;
        self.vlm.prepare(&|how| {
            let _ = desktop.status(how, None);
        })?;
        self.looks = self.config.max_steps;
        let mut steps = 0;
        while self.looks > 0 {
            self.looks -= 1;
            match self.turn() {
                Ok(Some(summary)) => {
                    let steps = steps + 1;
                    return Ok(LoopOutcome::Completed { summary, steps });
                }
                Ok(None) | Err(Halt::LookAgain) => steps += 1,
                Err(Halt::Stopped(reason)) => return Ok(LoopOutcome::Stopped { reason, steps }),
                Err(Halt::Refused(why) | Halt::Failed(why)) => return Err(why),
            }
        }
        Ok(LoopOutcome::MaxSteps { steps })
    }

    /// One look at the screen, and the steps the model takes from it. Gives
    /// its summary when it says it is done.
    fn turn(&mut self) -> Result<Option<String>, Halt> {
        self.wait_for_the_person()?;
        let (seen, tree) = self.observe()?;
        self.desktop.status(t!("Thinking…"), None)?;
        let begun = Instant::now();
        let thought = self.vlm.think(&seen);
        let mut reply = Reply {
            seen: tree,
            shown: Vec::new(),
            fresh: true,
        };
        loop {
            self.hear()?;
            match thought.next(Self::TICK) {
                Next::NotYet => self.film.roll(self.desktop),
                Next::End => return Ok(None),
                Next::Failed(_) if !reply.fresh => return Ok(None),
                Next::Failed(why) => return Err(Halt::Failed(why)),
                Next::Step(step) => {
                    // Not when a step before it held things up.
                    if reply.fresh {
                        self.film.timed(begun.elapsed());
                    }
                    self.hear()?;
                    let ends = matches!(step, EnhancedAssistanceStep::Done { .. });
                    let said = self.take(step, &mut reply)?;
                    if ends {
                        return Ok(Some(said));
                    }
                    reply.fresh = false;
                    self.rest(self.pace().rest())?;
                }
            }
        }
    }

    fn observe(&mut self) -> Result<(Observation, Value), DesktopError> {
        let frame = self.desktop.screenshot_clean(ScreenshotFrame::WIDEST)?;
        let tree = self.desktop.tree(false)?;
        // What a step may do is judged from the whole text, and stays here.
        let remote = self.vlm.is_remote();
        let redacted = remote.then(|| self.desktop.tree(true)).transpose()?;
        let told = redacted.as_ref().unwrap_or(&tree);
        self.touched = false;
        let screen = Screen::of(&frame);
        let seen = Observation {
            screenshot_png_base64: frame.png_base64,
            film: self.film.pictures(),
            width: frame.width,
            height: frame.height,
            tree_summary: compact_tree_summary(told, self.config.max_tree_nodes, screen),
            mode: self.config.mode,
            goal: self.goal.clone(),
            instructions: self.config.instructions.clone(),
            history: self.history.clone(),
        };
        Ok((seen, tree))
    }
}
