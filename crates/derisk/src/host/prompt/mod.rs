//! The command palette, drawn by GPUI inside the compositor: what it shows,
//! and what the person or an agent did to it.
//!
//! The answers come from another thread, a little after the input. So each
//! says whose hand it was, and what an agent pressed stays an agent's: it
//! cannot power off without asking, nor allow the model a step.

mod answer;
mod ask;
mod keys;
mod motion;
mod paint;

use std::collections::HashMap;

use derisk_gpui::palette::{Hand, Palette, PaletteView};
use mcsapi_compositor::{GpuiPicture, egui::Rect, smithay_gpui::Input};

use super::overlay::Link;

/// The session's part of the palette.
#[derive(Default)]
pub(super) struct Layer {
    pub(super) link: Link<PaletteView>,
    shown: Option<Palette>,
    /// What was typed before the window took over the query.
    early: Vec<(Input, Hand)>,
    /// Whose hand the window was last told of.
    hand: Option<Hand>,
    /// Icon files by the icon theme's generation and the icon's name.
    icons: HashMap<(u64, String), Option<String>>,
    /// The first revision of this opening: pictures of older ones are not
    /// shown.
    first: u64,
    /// When it opened, on the chrome's motion clock, and the search button
    /// it grows out of.
    opened: (f64, Option<Rect>),
    /// Copied from the field, for the clipboard.
    copied: Option<String>,
    /// Where the card was last frame.
    card: Option<Rect>,
    /// When the request sent from it was done.
    done_at: Option<f64>,
    /// When it began to fold into the dot, and the card it folds from.
    fold: Option<(f64, Rect)>,
}

impl Layer {
    /// The picture to show, once the window drew this opening.
    fn picture(&self) -> Option<&GpuiPicture> {
        let drawn = |picture: &&GpuiPicture| {
            PaletteView::revision(&picture.title).is_some_and(|drawn| drawn >= self.first)
        };
        self.shown.as_ref()?;
        self.link.picture().filter(drawn)
    }

    /// Whether the window has the query the session set last, so that keys
    /// no longer get lost in it.
    fn ready(&self) -> bool {
        let shown = self.shown.as_ref().map(|palette| palette.revision);
        let drawn = self.picture().map(|picture| &picture.title);
        shown.is_some() && drawn.and_then(|title| PaletteView::revision(title)) == shown
    }
}
