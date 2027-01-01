//! What the keys changed, for the shell to show.

use std::sync::mpsc::{Receiver, Sender, channel};

use derisk_nearest::Nearest as _;

use super::{Hardware, apply};

/// What a hardware key changed, as it is now.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Change {
    /// The speakers.
    Volume {
        /// How loud they are, in percent.
        percent: u8,
        /// Whether they are silent all the same.
        muted: bool,
    },
    /// Whether the microphone hears.
    Microphone(bool),
    /// How bright the screen is, in percent.
    Brightness(u8),
    /// How bright the keyboard's light is, in percent.
    KeyboardLight(u8),
    /// Whether the touchpad is on.
    Touchpad(bool),
}

impl Change {
    /// `level` of `max`, in percent.
    pub(super) fn percent(level: u32, max: u32) -> u8 {
        let part = f64::from(level) / f64::from(max.max(1));
        (part.min(1.0) * 100.0).round().nearest()
    }

    /// The speakers, or for `Hardware::MicMute` the microphone, out of what
    /// `wpctl get-volume` says: `Volume: 0.45 [MUTED]`.
    pub(super) fn heard(action: Hardware, said: &str) -> Option<Self> {
        let muted = said.contains("[MUTED]");
        if action == Hardware::MicMute {
            return Some(Self::Microphone(!muted));
        }
        let volume: f64 = said.split_whitespace().nth(1)?.parse().ok()?;
        Some(Self::Volume {
            percent: (volume.clamp(0.0, 1.0) * 100.0).round().nearest(),
            muted,
        })
    }
}

/// A thread that carries out the keys in the order they were pressed, so that
/// no key waits for `wpctl` or logind, and a held one ends on its last step.
#[derive(Debug)]
pub struct Keys(Sender<Hardware>);

impl Keys {
    /// Starts it. `changed` hears what each key changed.
    #[must_use]
    pub fn start(changed: impl Fn(Change) + Send + 'static) -> Self {
        let (keys, pressed) = channel();
        let thread = std::thread::Builder::new().name("hardware".into());
        let _ = thread.spawn(move || Self::carry_out(&pressed, changed));
        Self(keys)
    }

    fn carry_out(pressed: &Receiver<Hardware>, changed: impl Fn(Change)) {
        for action in pressed {
            match apply(action) {
                Ok(Some(change)) => changed(change),
                Ok(None) => {}
                Err(error) => tracing::debug!(?action, %error, "hardware key"),
            }
        }
    }

    /// Carries out `action` after those before it.
    pub fn press(&self, action: Hardware) {
        let _ = self.0.send(action);
    }
}
