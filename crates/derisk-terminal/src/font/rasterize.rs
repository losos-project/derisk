//! Fitting a letter into its cells.

use derisk_nearest::Nearest;
use swash::text::{Codepoint as _, JoiningType};

use super::{Fonts, Raster, Style, face::FaceIndex, shape::Drawn};

impl Fonts {
    /// Draws `text`, one letter with its marks, for `span` cells, from the
    /// left edge of the first, or `None` when no font has it.
    pub fn draw(&mut self, text: &str, style: Style, span: usize) -> Option<Raster> {
        let face = self.face_for(text, style)?;
        let drawn = self.compose(face, text, style, self.size, 1.0)?;
        let cells: u32 = span.nearest();
        let width = cells * u32::from(self.cell.width);
        let is_letter = |c: char| c.is_alphabetic() || c.combining_class() > 0;
        if !text.chars().any(is_letter) {
            return self.fit(face, text, style, drawn, width);
        }
        // The terminal's own letters are made for the cell.
        if self.primary.contains(&face) || drawn.advance() <= 0.0 {
            return Some(drawn.into_raster());
        }
        // Another font's are as wide as they like. They keep their height,
        // marks past the line included, and are narrowed when they have to
        // be. Joined ones fill the cell, so that the strokes meet.
        let room: f32 = width.nearest();
        let squeeze = room / drawn.advance();
        let joined = text.contains(Self::joiner())
            && text
                .chars()
                .any(|c| c.script().is_joined() && c.joining_type() != JoiningType::U);
        if joined || squeeze < 1.0 {
            let squeezed = self.compose(face, text, style, self.size, squeeze)?;
            return Some(squeezed.into_raster());
        }
        let aside: i32 = ((room - drawn.advance()) / 2.0).nearest();
        let mut raster = drawn.into_raster();
        raster.left += aside;
        Some(raster)
    }

    /// An icon or a symbol for cells `width` wide. One wider than that or
    /// taller than the cell is scaled down until it fits, and centred.
    fn fit(
        &mut self,
        face: FaceIndex,
        text: &str,
        style: Style,
        drawn: Drawn,
        width: u32,
    ) -> Option<Raster> {
        let raster = drawn.into_raster();
        let height = u32::from(self.cell.height);
        // Italics and a few symbols lean a pixel or two past their cell in
        // every monospace font; only a real overflow is worth shrinking.
        let slack = u32::from(self.cell.width / 6).max(1);
        if raster.width <= width + slack && raster.height <= height + 1 {
            return Some(raster);
        }
        let part = |room: u32, side: u32| -> f32 {
            let (room, side): (f32, f32) = (room.nearest(), side.nearest());
            room / side
        };
        let factor = part(width, raster.width)
            .min(part(height, raster.height))
            .min(1.0);
        let mut fitted = self
            .compose(face, text, style, self.size * factor, 1.0)?
            .into_raster();
        // Centre across the cells, and on the cell's middle vertically, the
        // way Nerd Fonts' own Mono builds place a shrunk icon.
        let (room, wide): (i32, i32) = (width.nearest(), fitted.width.nearest());
        fitted.left = (room - wide) / 2;
        let middle = self.cell.baseline - i32::from(self.cell.height / 2);
        let half: i32 = (fitted.height / 2).nearest();
        fitted.top = middle + half;
        Some(fitted)
    }
}
