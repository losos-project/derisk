//! The fonts with their atlas: each glyph rasterised on its first use and
//! found again after.

use std::collections::HashMap;

use super::{Atlas, Slot};
use crate::{
    boxdraw,
    font::{Fonts, Style},
};

/// What a glyph is cached by: the character, its style, and how many cells
/// it may cover.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
struct Key {
    c: char,
    style: Style,
    span: u8,
}

/// The fonts and the atlas, and which glyph is where.
pub struct Glyphs {
    pub fonts: Fonts,
    pub atlas: Atlas,
    /// `None` for a character no font draws, or one that draws nothing
    /// (a space), so neither is looked up again.
    slots: HashMap<Key, Option<Slot>>,
    /// Bumped whenever the atlas starts over, so a frame built across it
    /// knows its earlier glyphs moved.
    generation: u64,
}

impl Glyphs {
    pub fn new(fonts: Fonts) -> Self {
        Self {
            fonts,
            atlas: Atlas::new(),
            slots: HashMap::new(),
            generation: 0,
        }
    }

    /// Changes whenever slots handed out before stop being valid.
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

    /// The slot for `c`, rasterising it on first use. `span` is how many
    /// cells it may cover.
    pub fn get(&mut self, c: char, style: Style, span: u8) -> Option<Slot> {
        let key = Key { c, style, span };
        if let Some(slot) = self.slots.get(&key) {
            return *slot;
        }
        let slot = self.rasterize(key);
        self.slots.insert(key, slot);
        slot
    }

    fn rasterize(&mut self, key: Key) -> Option<Slot> {
        let raster = match boxdraw::raster(key.c, self.fonts.cell()) {
            Some(raster) => raster,
            None => {
                let (face, glyph) = self.fonts.lookup(key.c, key.style)?;
                let fit = self.fonts.cell().width * u32::from(key.span);
                self.fonts.rasterize(face, glyph, Some(fit))?
            }
        };
        if raster.width == 0 || raster.height == 0 {
            return None;
        }
        let (x, y) = match self.atlas.insert(&raster) {
            Some(at) => at,
            None => {
                // Full at its largest: start over. Glyphs already handed out
                // this frame point into the old contents, which the bumped
                // generation tells the frame builder.
                self.atlas.clear();
                self.slots.clear();
                self.generation += 1;
                self.atlas.insert(&raster)?
            }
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
