//! Reading the screens as the person sees them.

use std::fmt::Write as _;

use derisk_gpui_kit::reading::Screen;
use gpui::{App, Entity, Render, Window};

/// What the screens read so far show twice.
#[derive(Default)]
pub(crate) struct Twice(String);

impl Twice {
    /// Reads `page`, but for the words in `names`.
    pub(crate) fn read<V: Render + 'static>(
        &mut self,
        page: &str,
        names: &str,
        build: impl FnOnce(&mut Window, &mut App) -> Entity<V>,
    ) {
        let mut screen = Screen::open(1920.0, build).unwrap();
        let apart = |letter: char| !letter.is_alphanumeric();
        let names: Vec<&str> = names.split(apart).collect();
        let twice = screen.words("").unwrap().twice(&names);
        if !twice.is_empty() {
            let lines = screen.lines().unwrap();
            writeln!(self.0, "{page} shows twice:\n{twice}in {lines:#?}").unwrap();
        }
    }

    /// Does nothing more, or says what was found.
    pub(crate) fn nothing(self) {
        assert!(self.0.is_empty(), "{}", self.0);
    }
}
