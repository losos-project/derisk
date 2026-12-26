//! Laptop F-row and media keys: volume, brightness, playback, the
//! touchpad and the display toggle.
//!
//! Each key is a short command (`wpctl`, logind's `SetBrightness`, a
//! player's D-Bus method). Missing devices and tools do nothing, so a
//! desktop without a backlight or a keyboard light is fine.

mod audio;
mod brightness;
mod display;
mod kbd;
mod media;
mod touchpad;

pub use audio::volume_argv;
pub use brightness::step_level;
pub use kbd::LEDS_DIR;
pub use media::{mpris_call_argv, mpris_names, pick_player};
pub use touchpad::{CLASS_INPUT, DEVICES, set_touchpad, touchpad_event};

/// What a hardware key asks of the machine.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Hardware {
    /// The default sink, 5% down or up.
    Volume {
        /// Down, or up.
        down: bool,
    },
    /// The default sink's mute.
    Mute,
    /// The default source's mute (the microphone).
    MicMute,
    /// The panel backlight, 5% down or up.
    Brightness {
        /// Down, or up.
        down: bool,
    },
    /// The keyboard light, one step down or up.
    KbdBrightness {
        /// Down, or up.
        down: bool,
    },
    /// The keyboard light on or off.
    KbdToggle,
    /// A player's playback.
    Media(Media),
    /// The touchpad: `None` flips it, `Some` sets it.
    Touchpad {
        /// On, off, or flipped.
        on: Option<bool>,
    },
    /// Cycle connected displays. The compositor owns the outputs, so this
    /// is a no-op until mcsapi offers a command for it.
    Display,
}

/// A player's playback method.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Media {
    /// Play, or pause if it is already playing.
    PlayPause,
    /// Pause.
    Pause,
    /// Stop.
    Stop,
    /// The next track.
    Next,
    /// The previous track.
    Previous,
}

impl Media {
    fn method(self) -> &'static str {
        match self {
            Self::PlayPause => "PlayPause",
            Self::Pause => "Pause",
            Self::Stop => "Stop",
            Self::Next => "Next",
            Self::Previous => "Previous",
        }
    }
}

/// Carries out `action` on a thread of its own, so a key does not wait
/// for `wpctl` or logind. Missing devices and tools are a no-op.
pub fn run(action: Hardware) {
    let _ = std::thread::Builder::new()
        .name("hardware".into())
        .spawn(move || {
            if let Err(error) = apply(action) {
                tracing::debug!(?action, %error, "hardware key");
            }
        });
}

/// Carries out `action` on this thread.
///
/// # Errors
/// The tool refused, or could not be started.
pub fn apply(action: Hardware) -> Result<(), String> {
    match action {
        Hardware::Volume { .. } | Hardware::Mute | Hardware::MicMute => audio::apply(action),
        Hardware::Brightness { down } => brightness::apply(down),
        Hardware::KbdBrightness { down } => kbd::apply(Some(down)),
        Hardware::KbdToggle => kbd::apply(None),
        Hardware::Media(media) => media::apply(media),
        Hardware::Touchpad { on } => touchpad::apply(on),
        Hardware::Display => {
            display::cycle();
            Ok(())
        }
    }
}

fn run_argv(argv: &[String]) -> Result<(), String> {
    let (program, arguments) = argv.split_first().ok_or("empty command")?;
    let output = std::process::Command::new(program)
        .args(arguments)
        .output()
        .map_err(|e| e.to_string())?;
    if output.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).trim().to_owned())
    }
}

#[cfg(test)]
mod tests;
