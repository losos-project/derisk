//! Finding fonts, measuring the cell, and rasterising glyphs.
//!
//! The family comes from the theme ("Hack" by default). Its Nerd Font build,
//! "Hack Nerd Font", is tried first because it is the same letters with the
//! icons added in the Private Use Area, then the family itself, then the
//! symbols-only Nerd Font, so a theme naming any monospace font still gets
//! the icons a prompt or a file manager prints. A letter none of those has
//! is looked for in every other installed font with outlines, once, and the
//! answer is remembered.
//!
//! Nerd Font icons are drawn wider than a cell. A terminal can only give a
//! character the one cell its width says (two for a wide character), so an
//! icon followed by a blank cell is allowed to spill into it, as kitty and
//! WezTerm do, and anything still too big is scaled down to fit and centred.

mod face;
mod find;
mod lookup;
mod rank;
mod rasterize;
mod shape;
mod style;

use std::collections::HashMap;

use derisk_nearest::Nearest;
use swash::{scale::ScaleContext, shape::ShapeContext};

use face::{Face, FaceIndex};
pub use style::Style;

/// The cell every character is drawn in, in physical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cell {
    pub width: u16,
    pub height: u16,
    /// From the cell's top to the baseline.
    pub baseline: i32,
    /// From the baseline down to the underline's top.
    pub underline: i32,
    /// Underline and strikeout thickness.
    pub stroke: u16,
}

/// A rasterised glyph: an alpha mask and where it sits relative to the
/// baseline at the cell's left edge.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Raster {
    pub left: i32,
    pub top: i32,
    pub width: u32,
    pub height: u32,
    pub alpha: Vec<u8>,
}

/// The fonts in use at one size.
pub struct Fonts {
    db: fontdb::Database,
    faces: Vec<Face>,
    /// `faces` indices for the primary family's four styles.
    primary: [FaceIndex; 4],
    /// `faces` indices tried, in order, after the primary family.
    fallbacks: Vec<FaceIndex>,
    /// Faces loaded from the database, by its ID.
    loaded: HashMap<fontdb::ID, FaceIndex>,
    /// Every installed face that can be drawn, the best first, once a
    /// letter none of the named ones has was looked for.
    ranked: Vec<fontdb::ID>,
    /// Those with letters near each other, by the first of the block.
    blocks: HashMap<u32, Vec<fontdb::ID>>,
    /// Which face has a letter none of the named ones has; `None` when no
    /// installed font does.
    found: HashMap<String, Option<FaceIndex>>,
    shape: ShapeContext,
    scale: ScaleContext,
    size: f32,
    cell: Cell,
}

#[derive(Debug, thiserror::Error, miette::Diagnostic)]
pub enum Error {
    #[error("no monospace font is installed")]
    #[diagnostic(help(
        "install a monospace font, for example Hack Nerd Font, or name one in the theme's [fonts] monospace"
    ))]
    NoFont,
}

impl Fonts {
    /// Makes an Arabic letter take the form it has beside another one.
    #[must_use]
    pub const fn joiner() -> char {
        '\u{200d}'
    }

    /// The cell: the primary face's advance for "M" across, its ascent plus
    /// descent down, whole pixels so the grid never blurs.
    fn measure(&self) -> Cell {
        let font = self.faces[self.primary[0]].font();
        let metrics = font.metrics(&[]).scale(self.size);
        let glyph = font.charmap().map('M');
        let advance = font
            .glyph_metrics(&[])
            .scale(self.size)
            .advance_width(glyph);
        let ascent = metrics.ascent.round();
        let height = (metrics.ascent + metrics.descent + metrics.leading).round();
        Cell {
            width: advance.round().max(1.0).nearest(),
            height: height.max(1.0).nearest(),
            baseline: ascent.nearest(),
            underline: (-metrics.underline_offset).round().max(1.0).nearest(),
            stroke: metrics.stroke_size.round().max(1.0).nearest(),
        }
    }

    /// The cell at this size.
    #[must_use]
    pub fn cell(&self) -> Cell {
        self.cell
    }

    /// The size in physical pixels.
    #[must_use]
    pub fn size(&self) -> f32 {
        self.size
    }

    /// The same fonts at another size.
    pub fn resize(&mut self, size: f32) {
        self.size = size;
        self.cell = self.measure();
    }
}

/// Whether `c` is one of the icons Nerd Fonts adds: they live in the
/// Private Use Areas, which nothing else a terminal prints uses.
#[must_use]
pub fn is_icon(c: char) -> bool {
    matches!(c, '\u{e000}'..='\u{f8ff}' | '\u{f0000}'..='\u{ffffd}' | '\u{100000}'..='\u{10fffd}')
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The fonts this machine has, or `None` on one with no monospace font
    /// at all (a bare build sandbox), where these tests have nothing to
    /// measure.
    fn system() -> Option<Fonts> {
        Fonts::new("Hack", 16.0).ok()
    }

    #[test]
    fn cell_is_whole_pixels_and_holds_the_baseline() {
        let Some(fonts) = system() else { return };
        let cell = fonts.cell();
        assert!(cell.width >= 6 && cell.width <= 16, "{cell:?}");
        assert!(cell.height > cell.width, "{cell:?}");
        assert!(cell.baseline > 0 && cell.baseline < i32::from(cell.height));
    }

    #[test]
    fn fitted_glyphs_stay_in_their_cells() {
        let Some(mut fonts) = system() else { return };
        let cell = fonts.cell();
        for c in ['M', 'g', '\u{e0b0}', '\u{f115}', '\u{f0219}'] {
            let Some(raster) = fonts.draw(c.encode_utf8(&mut [0; 4]), Style::Regular, 1) else {
                continue;
            };
            let (width, height) = (u32::from(cell.width), u32::from(cell.height));
            assert!(raster.width <= width + width / 6 + 1, "{c:?}: {raster:?}");
            assert!(raster.height <= height + 1, "{c:?}");
        }
    }

    #[test]
    fn icons_are_private_use() {
        assert!(is_icon('\u{e0b0}'));
        assert!(is_icon('\u{f0219}'));
        assert!(!is_icon('a'));
        assert!(!is_icon('─'));
    }

    #[test]
    fn a_mark_is_drawn_on_its_letter() {
        let Some(mut fonts) = system() else { return };
        let plain = fonts.draw("c", Style::Regular, 1).unwrap();
        let marked = fonts.draw("c\u{30c}", Style::Regular, 1).unwrap();
        assert!(marked.top > plain.top, "{marked:?}");
        assert!(marked.width <= plain.width + 4, "{marked:?}");
    }
}
