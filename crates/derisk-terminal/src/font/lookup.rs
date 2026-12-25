//! Which face draws a character.

use swash::FontRef;

use super::{Fonts, Style, face::FaceIndex};

impl Fonts {
    /// The face that draws `c` in `style`, and its glyph: the primary family
    /// first, then the fallbacks, then whatever installed font has it.
    pub fn lookup(&mut self, c: char, style: Style) -> Option<(FaceIndex, u16)> {
        let styled = self.primary[style as usize];
        let regular = self.primary[0];
        for face in [styled, regular]
            .into_iter()
            .chain(self.fallbacks.iter().copied())
        {
            let glyph = self.faces[face].font().charmap().map(c);
            if glyph != 0 {
                return Some((face, glyph));
            }
        }
        let face = match self.found.get(&c) {
            Some(found) => *found,
            None => {
                let found = self.search(c);
                self.found.insert(c, found);
                found
            }
        }?;
        Some((face, self.faces[face].font().charmap().map(c)))
    }

    /// The first installed face with an outline for `c`. Faces with only
    /// colour bitmaps (emoji) are skipped: their glyphs would come out empty
    /// from an alpha-only rasteriser, hiding a font that could draw them.
    fn search(&mut self, c: char) -> Option<FaceIndex> {
        let id = self.db.faces().map(|face| face.id).find(|&id| {
            self.db
                .with_face_data(id, |data, index| {
                    let Some(font) = FontRef::from_index(data, index as usize) else {
                        return false;
                    };
                    let outlines = font.table(u32::from_be_bytes(*b"glyf")).is_some()
                        || font.table(u32::from_be_bytes(*b"CFF ")).is_some()
                        || font.table(u32::from_be_bytes(*b"CFF2")).is_some();
                    outlines && font.charmap().map(c) != 0
                })
                .unwrap_or(false)
        })?;
        self.face(id)
    }
}
