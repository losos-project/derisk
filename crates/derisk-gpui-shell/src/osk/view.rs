//! The keyboard's state between frames.

use std::collections::HashMap;

use derisk_motion::f;
use gpui::{Context, Window};

use super::{Board, Cap};
use crate::overlay::{Answers, Motion, Overlay, Title};
use derisk_gpui_kit::glyph::Glyphs;

/// The window's root. The session has the pointer, so nothing answers.
pub struct OskView {
    pub(super) board: Option<Board>,
    pub(super) motion: Motion,
    pub(super) glyphs: Glyphs,
    /// How often each key was typed by now, and when it last was.
    typed: HashMap<String, (u64, Option<f64>)>,
}

impl Overlay for OskView {
    type Ask = Board;
    type Reply = ();

    fn name() -> &'static str {
        "keyboard"
    }

    fn new(_: Answers<()>, _: &mut Context<Self>) -> Self {
        Self {
            board: None,
            motion: Motion::default(),
            glyphs: Glyphs::default(),
            typed: HashMap::new(),
        }
    }

    fn show(&mut self, board: Option<Board>, _: &mut Window, cx: &mut Context<Self>) {
        self.board = board;
        cx.notify();
    }
}

impl OskView {
    /// The title of the window once the keyboard that came up as `opening`
    /// is drawn in it.
    #[must_use]
    pub fn title(opening: u64) -> String {
        Title::of::<Self>(&opening.to_string())
    }

    /// How much `cap` glows: all of it when it was just typed, and nothing 9
    /// frames later, as the film's keys do.
    pub(super) fn heat(&mut self, cap: &Cap) -> f32 {
        let new = (cap.typed, None);
        let known = self.typed.entry(cap.name.clone()).or_insert(new);
        if known.0 != cap.typed {
            *known = (cap.typed, Some(self.motion.now()));
        }
        known.1.map_or(0.0, |at| 1.0 - self.motion.even(at, f(9)))
    }
}
