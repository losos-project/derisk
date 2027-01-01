//! What the person does and says while Enhanced Assistance runs.

use derisk_words::t;
use std::time::{Duration, Instant};

use derisk_enhanced_assistance::EnhancedAssistanceMode;

use crate::{
    desktop::DesktopClient,
    events::EnhancedAssistanceEvent,
    pace::Pace,
    runner::{EnhancedAssistanceRunner, Halt},
    vlm::VlmClient,
};

impl<D: DesktopClient, V: VlmClient> EnhancedAssistanceRunner<'_, D, V> {
    /// How often it wakes up when there is nothing to do.
    const IDLE: Duration = Duration::from_secs(1);

    pub(super) fn pace(&self) -> Pace {
        Pace(self.config.speed)
    }

    /// Waits for the person to ask for something, unless Enhanced Assistance is stopped.
    pub fn next_goal(&mut self) -> Option<String> {
        loop {
            match self.desktop.next_event(Self::IDLE) {
                Some(EnhancedAssistanceEvent::UserPrompt { text, .. })
                    if !Self::says_stop(&text) =>
                {
                    return Some(text);
                }
                Some(event) => match self.take_in(event) {
                    Err(Halt::Stopped(_)) => return None,
                    Ok(()) | Err(Halt::LookAgain | Halt::Refused(_) | Halt::Failed(_)) => {}
                },
                None => self.film.roll(self.desktop),
            }
        }
    }

    /// Takes in what happened since the last time.
    pub(super) fn hear(&mut self) -> Result<(), Halt> {
        let mut heard = Ok(());
        while let Some(event) = self.desktop.next_event(Duration::ZERO) {
            match self.take_in(event) {
                Ok(()) => {}
                Err(Halt::LookAgain) => heard = Err(Halt::LookAgain),
                halt => return halt,
            }
        }
        heard
    }

    /// Lets `time` pass, unless something happens that ends the step.
    pub(super) fn rest(&mut self, time: Duration) -> Result<(), Halt> {
        let until = Instant::now() + time;
        loop {
            self.hear()?;
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Ok(());
            }
            std::thread::sleep(left.min(Self::TICK));
        }
    }

    /// Holds still while the person uses the pointer or the keyboard.
    pub(super) fn wait_for_the_person(&mut self) -> Result<(), Halt> {
        self.hear()?;
        if self.paused && self.config.mode == EnhancedAssistanceMode::Act {
            self.desktop
                .status(t!("Paused while you use the computer"), None)?;
            while self.paused {
                self.rest(Self::TICK)?;
            }
        }
        Ok(())
    }

    /// Asks the person whether to go on with `what`.
    pub(super) fn may(&mut self, what: &str) -> Result<bool, Halt> {
        self.answer = None;
        self.desktop.status(t!("Waiting for you"), None)?;
        self.desktop.review(Some(what))?;
        loop {
            let heard = self.rest(Self::TICK);
            if let Some(allowed) = self.answer.take() {
                return heard.map(|()| allowed);
            }
            if heard.is_err() || self.config.mode != EnhancedAssistanceMode::Act {
                self.desktop.review(None)?;
                return heard.and(Err(Halt::LookAgain));
            }
        }
    }

    fn take_in(&mut self, event: EnhancedAssistanceEvent) -> Result<(), Halt> {
        match event {
            EnhancedAssistanceEvent::Stopped { reason } => return Err(Halt::Stopped(reason)),
            EnhancedAssistanceEvent::UserPrompt { text, .. } if Self::says_stop(&text) => {
                self.desktop.stop()?;
            }
            EnhancedAssistanceEvent::UserPrompt { text, .. } => {
                self.goal.extend(["\nThe person then said: ", &text]);
                self.history.push(format!("The person said: {text}"));
                self.looks = self.config.max_steps;
                let _ = self.desktop.overlay_clear();
                return Err(Halt::LookAgain);
            }
            EnhancedAssistanceEvent::ModeChanged { mode } => {
                self.config.mode = mode;
                self.history.push(format!("mode -> {mode:?}"));
            }
            EnhancedAssistanceEvent::Started { mode } => self.config.mode = mode,
            EnhancedAssistanceEvent::Settings {
                speed,
                instructions,
            } => {
                self.config.speed = speed;
                self.config.instructions = instructions;
            }
            EnhancedAssistanceEvent::Paused { paused } => {
                self.paused = paused;
                self.touched = true;
                self.pointer = None;
            }
            EnhancedAssistanceEvent::Reviewed { allowed } => self.answer = Some(allowed),
            EnhancedAssistanceEvent::Hearing { text } => {
                let so_far = text.trim_end_matches('.');
                let _ = self.desktop.status(&format!("“{so_far}…”"), None);
            }
            EnhancedAssistanceEvent::MicrophoneFailed { message } => {
                let _ = self.desktop.status(&message, Some(false));
            }
            EnhancedAssistanceEvent::Microphone { .. } => {}
        }
        Ok(())
    }

    /// Whether `text` is no more than a word to stop. It must not wait for
    /// the model to understand it.
    fn says_stop(text: &str) -> bool {
        let said = text.to_lowercase();
        let said = said.trim_matches(|c: char| !c.is_alphanumeric());
        [
            "stop",
            "stop it",
            "stop that",
            "stop now",
            "stop enhanced assistance",
            "cancel",
        ]
        .contains(&said)
    }
}
