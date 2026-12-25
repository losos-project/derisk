//! How the palette's card grows out of the search button, and folds into the
//! dot that carries a finished request to the focused window.

use std::time::Duration;

use derisk_motion::{DOT, ease, f};
use derisk_shell::prompt::Prompt;
use derisk_shell_ui::motion;
use mcsapi_compositor::canvas::{Canvas, Rect, Vec2};

use crate::Session;

/// How far along the card is.
#[derive(Clone, Copy, Debug)]
pub(super) struct Card {
    /// From the button to its own place.
    pub(super) grown: f32,
    /// Its contents' opacity.
    pub(super) shown: f32,
    /// The fold into the dot.
    pub(super) fold: Option<Fold>,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Fold {
    /// Where the card is by now.
    pub(super) rect: Rect,
    /// How far it has folded.
    pub(super) done: f32,
    /// How far the accent has flooded it.
    pub(super) flood: f32,
    /// What is left of its contents.
    pub(super) left: f32,
}

impl Card {
    /// How far it has folded.
    pub(super) fn folded(&self) -> f32 {
        self.fold.map_or(0.0, |fold| fold.done)
    }
}

impl Session {
    /// Starts the card over when the palette opened.
    pub(super) fn palette_opens(&mut self, canvas: &Canvas) {
        let layer = &mut self.palette;
        if layer.shown.is_none() {
            layer.first = self.ui.palette.revision();
            layer.opened = (motion::now(canvas), self.ui.search_rect());
            layer.card = None;
            layer.done_at = None;
            layer.fold = None;
        }
    }

    /// Where the card is on its way. `None` when it has folded away.
    ///
    /// It grows out of the search button as the film's does: the card morphs
    /// from the button to its own place (52 frames, expo-out) and its
    /// contents fade in over the last 16.
    pub(super) fn palette_motion(&mut self, canvas: &Canvas) -> Option<Card> {
        let (opened, _) = self.palette.opened;
        self.palette_done(canvas);
        let fold = self.palette.fold.map(|(at, from)| {
            // 16 frames, expo-out: the contents go over the first 7 and the
            // accent floods the card from the 4th.
            let done = motion::since(canvas, at, f(16), ease::OUT);
            let dot = Rect::from_center_size(from.center(), Vec2::new(DOT, DOT));
            Fold {
                rect: motion::lerp_rect(from, dot, done),
                done,
                flood: motion::since(canvas, at + f64::from(f(4)), f(12), ease::SMOOTH),
                left: 1.0 - motion::since(canvas, at, f(7), ease::SMOOTH),
            }
        });
        if let (Some((at, _)), Some(fold)) = (self.palette.fold, fold)
            && fold.done >= 1.0
        {
            self.ui.relay_from(at, fold.rect.center());
            self.dispatch(vec![Prompt::CLOSE]);
            return None;
        }
        Some(Card {
            grown: motion::since(canvas, opened, f(52), ease::OUT),
            shown: motion::since(canvas, opened + f64::from(f(36)), f(16), ease::SMOOTH),
            fold,
        })
    }

    /// Folds the card 30 frames after a request sent from it was done.
    fn palette_done(&mut self, canvas: &Canvas) {
        if self.palette.fold.is_some() {
            return;
        }
        let (true, Some(card)) = (self.ui.palette.went_through(&self.shell), self.palette.card)
        else {
            self.palette.done_at = None;
            return;
        };
        let now = motion::now(canvas);
        let folds = *self.palette.done_at.get_or_insert(now) + f64::from(f(30));
        if now >= folds {
            self.palette.fold = Some((folds, card));
            // The window's ring waits for the dot to reach it.
            self.ui.hold_ring(&self.shell);
        } else {
            let left = (folds - now) / 1000.0;
            canvas.request_repaint_after(Duration::from_secs_f64(left));
        }
    }
}
