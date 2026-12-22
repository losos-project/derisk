//! The keyboard on its way to a dialog.

use derisk::keyboard::Output;
use mcsapi_compositor::{
    KeyInput, KeyRoute, Keysym, Modifiers,
    smithay_gpui::{Input, Modifier, Mods, Request},
};

use super::Act;
use crate::host::Session;

/// A key as GPUI names it.
struct Key<'a>(&'a KeyInput);

impl Key<'_> {
    fn name(&self) -> Option<String> {
        let name = match self.0.sym {
            Keysym::Return | Keysym::KP_Enter => "enter",
            Keysym::Escape => "escape",
            Keysym::Tab | Keysym::ISO_Left_Tab => "tab",
            Keysym::BackSpace => "backspace",
            Keysym::Delete | Keysym::KP_Delete => "delete",
            Keysym::Left | Keysym::KP_Left => "left",
            Keysym::Right | Keysym::KP_Right => "right",
            Keysym::Up | Keysym::KP_Up => "up",
            Keysym::Down | Keysym::KP_Down => "down",
            Keysym::Home | Keysym::KP_Home => "home",
            Keysym::End | Keysym::KP_End => "end",
            Keysym::space => "space",
            sym => return sym.key_char().map(|c| c.to_lowercase().collect()),
        };
        Some(name.to_owned())
    }

    /// The text it types, when that is a character and no chord.
    fn text(&self) -> Option<String> {
        let Modifiers { ctrl, alt, .. } = self.0.mods;
        let typed = self.0.text.filter(|c| !c.is_control() && !(ctrl || alt));
        typed.map(String::from)
    }

    fn mods(&self) -> Mods {
        let held = self.0.mods;
        [
            (held.ctrl, Modifier::Control),
            (held.alt, Modifier::Alt),
            (held.shift, Modifier::Shift),
            (held.logo, Modifier::Logo),
        ]
        .into_iter()
        .filter(|(held, _)| *held)
        .fold(Mods::default(), |mods, (_, modifier)| mods.with(modifier))
    }

    /// Whether it pastes, which takes the compositor to ask for the text.
    fn pastes(&self) -> bool {
        self.0.mods.ctrl && self.0.sym == Keysym::v
    }
}

impl Session {
    /// Gives a key to the dialog on screen. An agent's only cancels it, with
    /// Escape.
    pub(in crate::host) fn sheet_key(&mut self, key: &KeyInput) -> KeyRoute {
        if self.shell.synthetic_input() {
            if key.pressed && key.sym == Keysym::Escape {
                self.sheet_act(Act::Cancel, 0, String::new());
            }
            return KeyRoute::Consume;
        }
        let key = Key(key);
        if key.pastes() {
            return KeyRoute::Chrome;
        }
        self.sheet_input(Input::Modifiers(key.mods()));
        if let Some(name) = key.name() {
            self.sheet_input(Input::Key {
                key: name,
                text: key.text(),
                pressed: key.0.pressed,
                repeat: false,
            });
        }
        KeyRoute::Consume
    }

    /// Gives what the on-screen keyboard typed to the dialog's field.
    /// Returns whether there is one. Its Enter answers nothing: only a
    /// direct tap on the button may.
    pub(in crate::host) fn sheet_typed(&mut self, typed: &Output) -> bool {
        let field = |q: &super::Question| q.sheet.field.is_some();
        if !self.sheet.shown.as_ref().is_some_and(field) || self.shell.synthetic_input() {
            return false;
        }
        match typed {
            Output::Text(text) => self.sheet_input(Input::Text(text.clone())),
            Output::Backspace => self.sheet_input(Input::Key {
                key: "backspace".to_owned(),
                text: None,
                pressed: true,
                repeat: false,
            }),
            Output::Enter => {}
        }
        true
    }

    /// Sends one input event to the dialog's window.
    pub(super) fn sheet_input(&self, input: Input) {
        if let (Some(handle), Some(picture)) = (&self.sheet.handle, self.sheet.ready()) {
            handle.send(Request::Input {
                window: picture.window,
                input,
            });
        }
    }
}
