//! The on-screen keyboard: the session follows the finger and types, and
//! GPUI draws the keys.

mod board;
mod paint;

use derisk_actions::action::Action;
use derisk_desktop::desktop::DesktopEntry;
use derisk_gpui_shell::osk::{Board, OskView};
use derisk_keyboard::{Keyboard, Output, Predictor, Touch};
use mcsapi_compositor::{Command, Input, Keysym, Modifiers};

use super::{Session, overlay::Link};

/// The session's part of the keyboard.
#[derive(Default)]
pub(super) struct Layer {
    pub(super) link: Link<OskView>,
    keyboard: Keyboard,
    touch: Touch,
    shown: Option<Board>,
    /// Whether a focused text field brought it up, so leaving the field takes
    /// it down again; one the person opened stays.
    pub(super) for_field: bool,
    /// Counts the times it came up.
    opening: u64,
    /// Whether it and the palette were on screen last frame.
    was: (bool, bool),
}

impl Layer {
    /// A keyboard that predicts app names too, below words the person used.
    pub(super) fn new<'a>(apps: impl Iterator<Item = &'a DesktopEntry>) -> Self {
        let mut keyboard = Keyboard::new();
        if let Some(path) = Predictor::default_path() {
            keyboard.predictor.load(&path);
        }
        let names = apps.flat_map(|app| app.name.split_whitespace());
        keyboard.predictor.add_vocabulary(names, 200);
        Self {
            keyboard,
            ..Self::default()
        }
    }

    /// The words it knows.
    pub(super) fn words(&mut self) -> &mut Predictor {
        &mut self.keyboard.predictor
    }

    /// Whether it learns what is typed: not a password.
    pub(super) fn learns(&mut self, learning: bool) {
        self.keyboard.set_learning(learning);
    }
}

impl Session {
    /// Hands on what was typed: to a dialog's field, the palette or the
    /// overview, and else to the focused window. That one goes the
    /// synthetic way agents' input takes, so the keyboard cannot confirm
    /// what only a direct tap may (the power-off dialog).
    fn osk_type(&mut self, typed: Output) {
        if self.sheet_typed(&typed) || self.palette_typed(&typed) || self.widgets_typed(&typed) {
            return;
        }
        if self.shell.overview_visible() {
            if !matches!(&typed, Output::Text(text) if !text.trim().is_empty()) {
                return;
            }
            // As on a hardware keyboard, what is typed there is searched for.
            let visible = Some(true);
            self.dispatch(vec![Action::Palette { visible }]);
            self.palette_typed(&typed);
            return;
        }
        let key = |sym| Input::Key {
            sym,
            mods: Modifiers::default(),
        };
        self.commands.push(Command::Input(match typed {
            Output::Text(text) => Input::Text(text),
            Output::Backspace => key(Keysym::BackSpace),
            Output::Enter => key(Keysym::Return),
        }));
    }
}
