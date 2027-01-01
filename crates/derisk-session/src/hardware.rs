//! Laptop F-row and media keys: volume, brightness, playback, Print.

use derisk_actions::action::Action;
use derisk_gpui_shell::osd::Told;
use derisk_services::hardware::{Change, Hardware, Keys, Media};
use derisk_words::t;
use mcsapi_compositor::{KeyInput, KeyRoute, Keysym, Remote};

use super::session::Session;

impl Session {
    /// Hardware keys the shell takes, so they never reach a window. Held
    /// volume and brightness keys keep stepping; mute and the rest fire
    /// once until released.
    pub(super) fn hardware_key(&mut self, key: &KeyInput) -> Option<KeyRoute> {
        if !key.pressed {
            return None;
        }
        let action = map(key.sym)?;
        let repeating = self.keyboard.holds(key.sym);
        if !repeating {
            self.keyboard.swallow(key.sym);
        }
        if !repeating || action.repeats() {
            self.carry_hardware(action);
        }
        Some(KeyRoute::Consume)
    }

    /// Starts carrying them out, and showing what they change.
    pub(super) fn start_hardware(&mut self, remote: Remote<Self>) {
        self.keyboard.start(Keys::start(move |change| {
            remote.run(move |session: &mut Self| session.tell(Told::from(Shown(change))));
        }));
    }

    fn carry_hardware(&mut self, action: KeyAction) {
        match action {
            KeyAction::Screenshot => self.dispatch(vec![Action::Screenshot]),
            KeyAction::Hardware(key) => self.keyboard.carry(key),
        }
    }
}

/// A change as the on-screen display says it.
struct Shown(Change);

impl From<Shown> for Told {
    fn from(Shown(change): Shown) -> Self {
        let (icon, text, level) = match change {
            Change::Volume { muted: true, .. } => ("audio-volume-muted", t!("Volume off"), None),
            Change::Volume { percent, .. } => {
                let icon = match percent {
                    0..34 => "audio-volume-low",
                    34..67 => "audio-volume-medium",
                    _ => "audio-volume-high",
                };
                (icon, t!("Volume"), Some(percent))
            }
            Change::Microphone(true) => ("audio-input-microphone", t!("Microphone on"), None),
            Change::Microphone(false) => ("microphone-disabled", t!("Microphone off"), None),
            Change::Brightness(percent) => ("display-brightness", t!("Brightness"), Some(percent)),
            Change::KeyboardLight(percent) => {
                ("keyboard-brightness", t!("Keyboard light"), Some(percent))
            }
            Change::Touchpad(true) => ("input-touchpad", t!("Touchpad on"), None),
            Change::Touchpad(false) => ("touchpad-disabled", t!("Touchpad off"), None),
        };
        let told = Self::new(icon, text);
        match level {
            Some(percent) => told.level(percent),
            None => told,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum KeyAction {
    Screenshot,
    Hardware(Hardware),
}

impl KeyAction {
    const fn repeats(self) -> bool {
        matches!(
            self,
            Self::Hardware(
                Hardware::Volume { .. }
                    | Hardware::Brightness { .. }
                    | Hardware::KbdBrightness { .. }
            )
        )
    }
}

fn map(sym: Keysym) -> Option<KeyAction> {
    let hw = KeyAction::Hardware;
    Some(match sym {
        Keysym::XF86_AudioLowerVolume => hw(Hardware::Volume { down: true }),
        Keysym::XF86_AudioRaiseVolume => hw(Hardware::Volume { down: false }),
        Keysym::XF86_AudioMute => hw(Hardware::Mute),
        Keysym::XF86_AudioMicMute => hw(Hardware::MicMute),
        Keysym::XF86_MonBrightnessDown => hw(Hardware::Brightness { down: true }),
        Keysym::XF86_MonBrightnessUp => hw(Hardware::Brightness { down: false }),
        Keysym::XF86_KbdBrightnessDown => hw(Hardware::KbdBrightness { down: true }),
        Keysym::XF86_KbdBrightnessUp => hw(Hardware::KbdBrightness { down: false }),
        Keysym::XF86_KbdLightOnOff => hw(Hardware::KbdToggle),
        Keysym::XF86_AudioPlay => hw(Hardware::Media(Media::PlayPause)),
        Keysym::XF86_AudioPause => hw(Hardware::Media(Media::Pause)),
        Keysym::XF86_AudioStop => hw(Hardware::Media(Media::Stop)),
        Keysym::XF86_AudioNext => hw(Hardware::Media(Media::Next)),
        Keysym::XF86_AudioPrev => hw(Hardware::Media(Media::Previous)),
        Keysym::XF86_TouchpadToggle => hw(Hardware::Touchpad { on: None }),
        Keysym::XF86_TouchpadOn => hw(Hardware::Touchpad { on: Some(true) }),
        Keysym::XF86_TouchpadOff => hw(Hardware::Touchpad { on: Some(false) }),
        Keysym::XF86_Display => hw(Hardware::Display),
        Keysym::Print | Keysym::Sys_Req => KeyAction::Screenshot,
        _ => return None,
    })
}

#[cfg(test)]
mod tests;
