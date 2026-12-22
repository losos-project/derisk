//! How a window is shared between the words and the picture.

use crate::{Along, Frame};

/// The window's size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Room {
    /// Its width.
    pub w: f32,
    /// Its height.
    pub h: f32,
}

impl Room {
    /// A window narrower than this has room for the words alone.
    const NARROW: f32 = 900.0;

    /// A window `w` by `h`.
    #[must_use]
    pub fn new(w: f32, h: f32) -> Self {
        Self {
            w: w.max(1.0),
            h: h.max(1.0),
        }
    }

    /// Whether the words take all of it.
    #[must_use]
    pub fn is_narrow(self) -> bool {
        self.w < Self::NARROW
    }

    /// The margin beside the words.
    #[must_use]
    pub fn gutter(self) -> f32 {
        (self.w * 0.055).clamp(20.0, 110.0)
    }

    /// Where the words stand: the left of the window, or all of a narrow one.
    #[must_use]
    pub fn words(self) -> Frame {
        let gutter = self.gutter();
        let w = if self.is_narrow() {
            self.w - 2.0 * gutter
        } else {
            (self.w * 0.35).clamp(380.0, 600.0)
        };
        Frame::new(gutter, 0.0, w, self.h)
    }

    /// What is left for the picture, to the right of the words.
    #[must_use]
    pub fn stage(self) -> Frame {
        let words = self.words();
        let x = if self.is_narrow() {
            self.w * 0.5
        } else {
            words.x + words.w + self.gutter() * 0.5
        };
        Frame::new(x, 0.0, self.w - x, self.h)
    }

    /// The whole of it.
    #[must_use]
    pub fn frame(self) -> Frame {
        Frame::new(0.0, 0.0, self.w, self.h)
    }

    /// Tells pictures drawn for one window size from those for another.
    #[must_use]
    pub fn name(self) -> String {
        format!("{:.0}x{:.0}", self.w, self.h)
    }

    /// The head and the foot of an SVG this size, `body` between them.
    #[must_use]
    pub fn svg(self, body: &str) -> String {
        Self::svg_of(self.w, self.h, body)
    }

    /// An SVG `w` by `h`.
    #[must_use]
    pub fn svg_of(w: f32, h: f32, body: &str) -> String {
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">{body}</svg>"#
        )
    }

    /// `value` at 1280 by 800, scaled to this window.
    #[must_use]
    pub fn scaled(self, value: f32) -> f32 {
        value * Along::mix(self.w / 1280.0, self.h / 800.0, 0.5)
    }
}
