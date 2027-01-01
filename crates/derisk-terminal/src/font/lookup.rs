//! Which face draws a letter.

use swash::{
    FontRef,
    text::{Category, Codepoint as _},
};

use super::{
    Fonts, Style,
    face::{Face, FaceIndex},
    rank::Rank,
};

impl Fonts {
    /// The face that draws `text`, one letter with its marks: the primary
    /// family first, then the fallbacks, then whatever installed font has
    /// it. A face without one of the marks is used when none has them all.
    pub(super) fn face_for(&mut self, text: &str, style: Style) -> Option<FaceIndex> {
        let first = text.chars().find(|&c| !Self::is_invisible(c))?;
        self.named(text, style)
            .or_else(|| self.search(text))
            .or_else(|| {
                let first = first.to_string();
                self.named(&first, style).or_else(|| self.search(&first))
            })
    }

    /// The first of the primary family and the fallbacks with every
    /// character of `text`.
    fn named(&self, text: &str, style: Style) -> Option<FaceIndex> {
        [self.primary[style as usize], self.primary[0]]
            .into_iter()
            .chain(self.fallbacks.iter().copied())
            .find(|&face| Self::draws(self.faces[face].font(), text))
    }

    /// Whether `font` has every character of `text`.
    fn draws(font: FontRef<'_>, text: &str) -> bool {
        let map = font.charmap();
        text.chars()
            .all(|c| Self::is_invisible(c) || map.map(c) != 0)
    }

    /// Whether `c` only changes the characters beside it, so that a font
    /// may do without it.
    fn is_invisible(c: char) -> bool {
        c.category() == Category::Format || matches!(c, '\u{fe00}'..='\u{fe0f}')
    }

    /// The best installed face with an outline for every character of
    /// `text`, remembered.
    fn search(&mut self, text: &str) -> Option<FaceIndex> {
        if let Some(found) = self.found.get(text) {
            return *found;
        }
        let first = text.chars().find(|&c| !Self::is_invisible(c))?;
        let id = self.near(first).iter().copied().find(|&id| {
            let draws = |font: FontRef<'_>| Self::draws(font, text);
            self.with_font(id, draws).unwrap_or(false)
        });
        let found = id.and_then(|id| self.face(id));
        self.found.insert(text.to_owned(), found);
        found
    }

    /// The installed faces for the letters around `c`, the best first. One
    /// with few of them, such as a font of numbers that borrows a letter,
    /// comes after the rest, so that a word is in one font.
    fn near(&mut self, c: char) -> Vec<fontdb::ID> {
        // 128 neighbouring characters are taken for one script.
        let block = u32::from(c) & !0x7f;
        if let Some(near) = self.blocks.get(&block) {
            return near.clone();
        }
        if self.ranked.is_empty() {
            self.ranked = self.rank();
        }
        let letters: Vec<char> = (block..=block | 0x7f).filter_map(char::from_u32).collect();
        let has = |font: FontRef<'_>| {
            let map = font.charmap();
            letters.iter().filter(|&&c| map.map(c) != 0).count()
        };
        let mut faces: Vec<(usize, fontdb::ID)> = self
            .ranked
            .iter()
            .filter_map(|&id| Some((self.with_font(id, has)?, id)))
            .filter(|&(has, _)| has > 0)
            .collect();
        let most = faces.iter().map(|&(has, _)| has).max().unwrap_or(0);
        faces.sort_by_key(|&(has, _)| has * 2 < most);
        let near: Vec<fontdb::ID> = faces.into_iter().map(|(_, id)| id).collect();
        self.blocks.insert(block, near.clone());
        near
    }

    /// The installed faces, the best first. Faces with only colour bitmaps
    /// (emoji) are left out: their glyphs would come out empty from an
    /// alpha-only rasteriser, hiding a font that could draw them.
    fn rank(&self) -> Vec<fontdb::ID> {
        let outlines = |font: FontRef<'_>| {
            [b"glyf", b"CFF ", b"CFF2"]
                .iter()
                .any(|table| font.table(u32::from_be_bytes(**table)).is_some())
                .then(|| Face::is_variable(font))
        };
        let mut ranked: Vec<(Rank, fontdb::ID)> = self
            .db
            .faces()
            .filter_map(|info| {
                let variable = self.with_font(info.id, outlines)??;
                Some((Rank::of(info, variable)?, info.id))
            })
            .collect();
        ranked.sort();
        ranked.into_iter().map(|(_, id)| id).collect()
    }

    /// What `look` finds in the installed face `id`.
    fn with_font<T>(&self, id: fontdb::ID, look: impl Fn(FontRef<'_>) -> T) -> Option<T> {
        self.db
            .with_face_data(id, |data, index| {
                FontRef::from_index(data, index as usize).map(look)
            })
            .flatten()
    }
}
