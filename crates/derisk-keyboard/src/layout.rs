//! Where the keys and the suggestions are: the rows of each page and their
//! tap areas.

use mcsapi::Geometry;

use super::{Key, Keyboard, Page};
use derisk_geom::geom::rect;
use derisk_nearest::Nearest;

/// Height of one row of keys, in logical pixels.
pub const ROW_HEIGHT: i32 = 48;
/// Height of the suggestion strip above the keys.
pub const SUGGESTION_HEIGHT: i32 = 40;
/// Rows of keys on every page.
pub const ROWS: i32 = 4;
/// The keyboard's total height.
pub const HEIGHT: i32 = SUGGESTION_HEIGHT + ROWS * ROW_HEIGHT + 8;
/// Suggestions shown at once.
pub const SUGGESTIONS: usize = 3;

/// Each row's keys and their widths, in tenths of the keyboard's width.
fn rows(page: Page) -> [Vec<(Key, i32)>; 4] {
    let chars = |s: &str| s.chars().map(|c| (Key::Char(c), 10)).collect::<Vec<_>>();
    let bottom = vec![
        (Key::Page, 15),
        (Key::Char(','), 10),
        (Key::Space, 50),
        (Key::Char('.'), 10),
        (Key::Enter, 15),
    ];
    match page {
        Page::Letters => {
            let mut third = vec![(Key::Shift, 15)];
            third.extend(chars("zxcvbnm"));
            third.push((Key::Backspace, 15));
            [chars("qwertyuiop"), chars("asdfghjkl"), third, bottom]
        }
        Page::Symbols => {
            let mut third = chars("*\"':;!?");
            third.insert(0, (Key::Char('_'), 15));
            third.push((Key::Backspace, 15));
            [chars("1234567890"), chars("@#$%&-+()/"), third, bottom]
        }
    }
}

impl Keyboard {
    /// Each key's tap area inside `area`, top row first, below the
    /// suggestion strip. Every row spans the full width.
    pub fn keys(&self, area: Geometry) -> impl Iterator<Item = (Key, Geometry)> + use<> {
        let top = area.loc.y + SUGGESTION_HEIGHT;
        (0..)
            .zip(rows(self.page))
            .flat_map(move |(above, row): (i32, _)| {
                let units: i32 = row.iter().map(|(_, w)| w).sum();
                // Short rows (the home row) are centered, as on a real keyboard.
                let full = units.max(100);
                let start = area.loc.x * full + (full - units) * area.size.w / 2;
                let y = top + above * ROW_HEIGHT;
                row.into_iter().scan(start, move |x, (key, w)| {
                    let left = *x / full;
                    *x += w * area.size.w;
                    Some((key, rect(left, y, *x / full - left, ROW_HEIGHT)))
                })
            })
    }

    /// The suggestion strip's cells inside `area`.
    #[must_use]
    pub fn suggestion_cells(area: Geometry) -> [Geometry; SUGGESTIONS] {
        let cells: i32 = SUGGESTIONS.nearest();
        let cell = area.size.w / cells;
        std::array::from_fn(|index| {
            let earlier: i32 = index.nearest();
            let before = cell * earlier;
            // The last one takes what the division left over.
            let width = if index + 1 == SUGGESTIONS {
                area.size.w - before
            } else {
                cell
            };
            rect(area.loc.x + before, area.loc.y, width, SUGGESTION_HEIGHT)
        })
    }
}
