//! The keyboard as the windows of the session's GPUI app take it.

use derisk::keyboard::Output;
use mcsapi_compositor::{
    KeyInput, Keysym, Modifiers,
    canvas::{Canvas, Event},
    smithay_gpui::{Input, Modifier, Mods},
};

/// A key as GPUI names it.
pub(in crate::host) struct Key<'a>(pub(in crate::host) &'a KeyInput);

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
    pub(in crate::host) fn pastes(&self) -> bool {
        self.0.mods.ctrl && self.0.sym == Keysym::v
    }

    /// What it is to a window.
    pub(in crate::host) fn inputs(&self) -> Vec<Input> {
        let key = self.name().map(|key| Input::Key {
            key,
            text: self.text(),
            pressed: self.0.pressed,
            repeat: false,
        });
        std::iter::once(Input::Modifiers(self.mods()))
            .chain(key)
            .collect()
    }

    /// A press of the key GPUI calls `name`.
    pub(in crate::host) fn press(name: &str) -> Input {
        Input::Key {
            key: name.to_owned(),
            text: None,
            pressed: true,
            repeat: false,
        }
    }

    /// What the on-screen keyboard typed.
    pub(in crate::host) fn typed(typed: &Output) -> Input {
        match typed {
            Output::Text(text) => Input::Text(text.clone()),
            Output::Backspace => Self::press("backspace"),
            Output::Enter => Self::press("enter"),
        }
    }
}

/// What Ctrl+V fetched for the chrome this frame.
pub(in crate::host) fn pasted(canvas: &Canvas) -> Option<Input> {
    let frame = canvas.frame();
    let text = frame.input.events.iter().filter_map(|event| match event {
        Event::Pasted(text) => Some(text.as_str()),
        _ => None,
    });
    let text: String = text.collect();
    (!text.is_empty()).then_some(Input::Text(text))
}
