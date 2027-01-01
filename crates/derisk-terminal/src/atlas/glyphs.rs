//! The fonts with their atlas: each glyph rasterised on its first use and
//! found again after.

use std::collections::HashMap;

use super::{Atlas, Slot};
use crate::{
    boxdraw,
    font::{Fonts, Style},
};

/// What a glyph is cached by: its text, its style, and how many cells it
/// may cover.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
struct Key {
    text: Text,
    style: Style,
    span: usize,
}

/// A letter: nearly always one character, kept without an allocation.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
enum Text {
    One(char),
    Marked(Box<str>),
}

impl Text {
    fn new(text: &str) -> Self {
        let mut chars = text.chars();
        match (chars.next(), chars.next()) {
            (Some(c), None) => Self::One(c),
            _ => Self::Marked(text.into()),
        }
    }
}

/// The fonts and the atlas, and which glyph is where.
pub struct Glyphs {
    pub fonts: Fonts,
    pub atlas: Atlas,
    /// `None` for a letter no font draws, or one that draws nothing
    /// (a space), so neither is looked up again.
    slots: HashMap<Key, Option<Slot>>,
    /// Bumped whenever the atlas starts over, so a frame built across it
    /// knows its earlier glyphs moved.
    generation: u64,
}

impl Glyphs {
    #[must_use]
    pub fn new(fonts: Fonts) -> Self {
        Self {
            fonts,
            atlas: Atlas::new(),
            slots: HashMap::new(),
            generation: 0,
        }
    }

    /// Changes whenever slots handed out before stop being valid.
    #[must_use]
    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// The fonts at another size; every glyph is rasterised again.
    pub fn resize(&mut self, size: f32) {
        self.fonts.resize(size);
        self.slots.clear();
        self.atlas.clear();
        self.generation += 1;
    }

    /// The slot for `text`, one letter with its marks, rasterising it on
    /// first use. `span` is how many cells it may cover.
    pub fn get(&mut self, text: &str, style: Style, span: usize) -> Option<Slot> {
        let key = Key {
            text: Text::new(text),
            style,
            span,
        };
        if let Some(slot) = self.slots.get(&key) {
            return *slot;
        }
        let slot = self.rasterize(text, &key);
        self.slots.insert(key, slot);
        slot
    }

    fn rasterize(&mut self, text: &str, key: &Key) -> Option<Slot> {
        let cell = self.fonts.cell();
        let drawn = match key.text {
            Text::One(c) => boxdraw::raster(c, cell),
            Text::Marked(_) => None,
        };
        let raster = match drawn {
            Some(raster) => raster,
            None => self.fonts.draw(text, key.style, key.span)?,
        };
        if raster.width == 0 || raster.height == 0 {
            return None;
        }
        let (x, y) = if let Some(at) = self.atlas.insert(&raster) {
            at
        } else {
            // Full at its largest: start over. Glyphs already handed out
            // this frame point into the old contents, which the bumped
            // generation tells the frame builder.
            self.atlas.clear();
            self.slots.clear();
            self.generation += 1;
            self.atlas.insert(&raster)?
        };
        Some(Slot {
            x,
            y,
            width: raster.width,
            height: raster.height,
            left: raster.left,
            top: raster.top,
        })
    }
}
