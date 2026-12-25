//! What was picked, and where a point of the window lies in the screenshot.

use std::{fmt, str::FromStr};

use derisk_nearest::Nearest;

/// What was picked, in the screenshot's pixels.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Answer {
    /// A pixel, for a color.
    Point {
        /// Column.
        x: u32,
        /// Row.
        y: u32,
    },
    /// A rectangle, never empty.
    Area {
        /// Left column.
        x: u32,
        /// Top row.
        y: u32,
        /// Columns.
        width: u32,
        /// Rows.
        height: u32,
    },
}

impl fmt::Display for Answer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Point { x, y } => write!(f, "{x} {y}"),
            Self::Area {
                x,
                y,
                width,
                height,
            } => write!(f, "{x} {y} {width} {height}"),
        }
    }
}

impl FromStr for Answer {
    type Err = String;

    fn from_str(line: &str) -> Result<Self, String> {
        let numbers: Vec<u32> = line
            .split_whitespace()
            .map(|n| n.parse().map_err(|_| format!("not a number: {n}")))
            .collect::<Result<_, _>>()?;
        match numbers[..] {
            [x, y] => Ok(Self::Point { x, y }),
            [x, y, width, height] if width > 0 && height > 0 => Ok(Self::Area {
                x,
                y,
                width,
                height,
            }),
            _ => Err(format!("not a point or an area: {line}")),
        }
    }
}

/// The screenshot's pixel under `at`, a point in a window of `view` size
/// that shows the whole screenshot of `image` size stretched over it.
#[must_use]
pub fn to_image(at: (f32, f32), view: (f32, f32), image: (u32, u32)) -> (u32, u32) {
    let axis = |at: f32, view: f32, size: u32| {
        if view <= 0.0 || size == 0 {
            return 0;
        }
        // Truncating picks the pixel the point falls inside.
        let across: f32 = size.nearest();
        let pixel: u32 = (at / view * across).nearest();
        pixel.min(size - 1)
    };
    (axis(at.0, view.0, image.0), axis(at.1, view.1, image.1))
}

/// The area between two corners a drag went from and to, in the
/// screenshot's pixels, including both corner pixels.
#[must_use]
pub fn area(from: (u32, u32), to: (u32, u32)) -> Answer {
    let (x, y) = (from.0.min(to.0), from.1.min(to.1));
    Answer::Area {
        x,
        y,
        width: from.0.max(to.0) - x + 1,
        height: from.1.max(to.1) - y + 1,
    }
}
