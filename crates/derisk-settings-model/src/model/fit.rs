//! How a background fills a screen of a different shape.

use derisk_nearest::Nearest;
use derisk_words::t;
use mcsapi_canvas::{Pos2, Rect, Vec2};

/// How a picture or video fills a screen of a different shape.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Fit {
    /// Cover the screen, cropping the overflow.
    #[default]
    Fill,
    /// Show all of it, with bars of the first color around it.
    Fit,
    /// Cover the screen, distorting it.
    Stretch,
    /// Actual size in the middle.
    Center,
    /// Repeat at actual size.
    Tile,
}

impl Fit {
    /// Every mode, in display order.
    pub const ALL: [Self; 5] = [
        Self::Fill,
        Self::Fit,
        Self::Stretch,
        Self::Center,
        Self::Tile,
    ];

    /// Where a `size` picture lands on `screen`, as the rectangle to draw and
    /// the part of the texture to sample (in 0–1 texture coordinates; above 1
    /// repeats, for tiling).
    #[must_use]
    pub fn place(self, size: [usize; 2], screen: Rect) -> (Rect, Rect) {
        let full = Rect::WHOLE;
        let [w, h]: [f32; 2] = size.map(|side| side.max(1).nearest());
        match self {
            Fit::Stretch => (screen, full),
            Fit::Fill => {
                // Sample the centered part of the picture with the screen's shape.
                let scale = (screen.width() / w).max(screen.height() / h);
                let (uw, uh) = (screen.width() / (w * scale), screen.height() / (h * scale));
                let uv = Rect::from_center_size(Pos2::new(0.5, 0.5), Vec2::new(uw, uh));
                (screen, uv)
            }
            Fit::Fit => {
                let scale = (screen.width() / w).min(screen.height() / h);
                (
                    Rect::from_center_size(screen.center(), Vec2::new(w * scale, h * scale)),
                    full,
                )
            }
            Fit::Center => {
                // Actual size, cropped to the screen when larger.
                let shown = Vec2::new(w.min(screen.width()), h.min(screen.height()));
                let uv = Rect::from_center_size(
                    Pos2::new(0.5, 0.5),
                    Vec2::new(shown.x / w, shown.y / h),
                );
                (Rect::from_center_size(screen.center(), shown), uv)
            }
            Fit::Tile => (
                screen,
                Rect::from_min_size(
                    Pos2::new(0.0, 0.0),
                    Vec2::new(screen.width() / w, screen.height() / h),
                ),
            ),
        }
    }

    /// The mode's label in the Settings app.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Fill => t!("Fill"),
            Self::Fit => t!("Fit"),
            Self::Stretch => t!("Stretch"),
            Self::Center => t!("Center"),
            Self::Tile => t!("Tile"),
        }
    }
}
