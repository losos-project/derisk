//! Reads the letters back from what a window painted.

use std::{
    borrow::Cow,
    cmp::Ordering,
    sync::{Arc, Mutex, PoisonError},
};

use gpui::{
    AtlasKey, AtlasTextureId, AtlasTextureKind, AtlasTile, BgraImage, Bounds, DevicePixels,
    MonochromeSprite, PlatformAtlas, PlatformHeadlessRenderer, Point, Result, ScaledPixels, Scene,
    Size, TileId, point,
};

use super::letters::Letters;

/// Names each tile by the letter on it, and keeps no pictures.
struct Tiles;

impl Tiles {
    /// The texture of letters. Icons are in another.
    const fn letters() -> u32 {
        1
    }
}

impl PlatformAtlas for Tiles {
    fn get_or_insert_with<'a>(
        &self,
        key: AtlasKey,
        build: &mut dyn FnMut() -> Result<Option<(Size<DevicePixels>, Cow<'a, [u8]>)>>,
    ) -> Result<Option<AtlasTile>> {
        let (index, tile) = match &key {
            AtlasKey::Glyph(glyph) => (Self::letters(), glyph.glyph_id.0),
            AtlasKey::Svg(_) | AtlasKey::Image(_) => (0, 0),
        };
        Ok(build()?.map(|(size, _)| AtlasTile {
            texture_id: AtlasTextureId {
                index,
                kind: AtlasTextureKind::Monochrome,
            },
            tile_id: TileId(tile),
            padding: 0,
            bounds: Bounds::new(point(0.into(), 0.into()), size),
        }))
    }

    fn remove(&self, _: &AtlasKey) {}

    fn remove_where(&self, _: &mut dyn FnMut(&AtlasKey) -> bool) {}

    fn texture_bytes(&self, _: AtlasTextureId) -> usize {
        0
    }

    fn take_glyphs_invalidated(&self) -> bool {
        false
    }
}

/// A line of text, and where in the picture it begins.
type Line = (Point<ScaledPixels>, String);

/// The lines of text in the last picture of a window, from the top.
#[derive(Clone, Default)]
pub(super) struct Ink(Arc<Mutex<Vec<Line>>>);

impl Ink {
    pub(super) fn lines(&self) -> Vec<String> {
        let lines = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        lines.iter().map(|(_, text)| text.clone()).collect()
    }

    /// Where the lines that read `text` begin, from the top.
    pub(super) fn places(&self, text: &str) -> Vec<Point<ScaledPixels>> {
        let lines = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let found = lines.iter().filter(|(_, line)| line == text);
        found.map(|(place, _)| *place).collect()
    }

    /// Whether any of `sprite` is seen, and not cut off by what scrolls.
    fn seen(sprite: &MonochromeSprite) -> bool {
        let shown = sprite.bounds.intersect(&sprite.content_mask.bounds);
        sprite.tile.texture_id.index == Tiles::letters()
            && shown.size.width.0 > 0.0
            && shown.size.height.0 > 0.0
            && sprite.color.a > 0.0
    }

    /// From top to bottom, and then from left to right.
    fn order(one: &MonochromeSprite, other: &MonochromeSprite) -> Ordering {
        let line = |sprite: &MonochromeSprite| sprite.bounds.bottom().0;
        let left = |sprite: &MonochromeSprite| sprite.bounds.left().0;
        line(one)
            .total_cmp(&line(other))
            .then(left(one).total_cmp(&left(other)))
    }

    /// Whether `next` stands right after `last`, in the same text.
    fn follows(last: &MonochromeSprite, next: &MonochromeSprite) -> bool {
        let (last, next) = (last.bounds, next.bounds);
        let gap = (next.left().0 - last.right().0).abs();
        last.size.height == next.size.height && last.bottom() == next.bottom() && gap <= 2.0
    }

    fn read(scene: &Scene) -> Vec<Line> {
        let sprites = scene.monochrome_sprites.iter();
        let mut sprites: Vec<_> = sprites.filter(|sprite| Self::seen(sprite)).collect();
        sprites.sort_by(|one, other| Self::order(one, other));
        let lines = sprites.chunk_by(|last, next| Self::follows(last, next));
        let letter = |sprite: &&MonochromeSprite| Letters::of(gpui::GlyphId(sprite.tile.tile_id.0));
        let mut texts: Vec<(&MonochromeSprite, Line)> = Vec::new();
        for line in lines {
            let text: String = line.iter().filter_map(letter).collect();
            let wrapped = text.starts_with(char::is_lowercase);
            let over = texts.iter_mut().rev();
            let mut over = over.filter(|(last, _)| wrapped && Self::under(last, line[0]));
            if let Some((last, (_, above))) = over.next() {
                *last = line[0];
                // A path goes on under its slash, and a sentence under a space.
                let between = if above.ends_with('/') { "" } else { " " };
                above.extend([between, text.trim_start()]);
            } else {
                texts.push((line[0], (line[0].bounds.center(), text)));
            }
        }
        texts.into_iter().map(|(_, line)| line).collect()
    }

    /// Whether `next` begins the line under the one that `last` begins.
    fn under(last: &MonochromeSprite, next: &MonochromeSprite) -> bool {
        let (last, next) = (last.bounds, next.bounds);
        let down = next.bottom().0 - last.bottom().0;
        last.size.height == next.size.height
            && (last.left().0 - next.left().0).abs() <= 1.0
            && down > 0.0
            && down <= 2.0 * last.size.height.0
    }
}

impl PlatformHeadlessRenderer for Ink {
    fn render_scene_to_image(&mut self, scene: &Scene, _: Size<DevicePixels>) -> Result<BgraImage> {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Self::read(scene);
        BgraImage::from_bgra(1, 1, vec![0; 4])
    }

    fn render_scene(&mut self, _: &Scene, _: Size<DevicePixels>) -> Result<()> {
        Ok(())
    }

    fn sprite_atlas(&self) -> Arc<dyn PlatformAtlas> {
        Arc::new(Tiles)
    }
}
