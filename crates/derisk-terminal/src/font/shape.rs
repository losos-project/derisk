//! Putting a letter and its marks together as the font says, and drawing
//! the result as one mask.

use derisk_nearest::Nearest;
use swash::{
    scale::{Render, Source, StrikeWith, image::Image},
    shape::Direction,
    text::{BidiClass, Codepoint as _, Script},
    zeno::{Angle, Format, Transform, Vector},
};

use super::{
    Fonts, Raster, Style,
    face::{Face, FaceIndex},
};

/// One glyph of a letter, from where the letter starts on the baseline.
struct Placed {
    glyph: u16,
    x: f32,
    y: f32,
}

/// A letter as a mask, and how far it moves the text on.
pub(super) struct Drawn {
    raster: Raster,
    advance: f32,
}

impl Drawn {
    /// How far it moves the text on.
    pub(super) const fn advance(&self) -> f32 {
        self.advance
    }

    /// The mask alone.
    pub(super) fn into_raster(self) -> Raster {
        self.raster
    }
}

impl Fonts {
    /// Draws `text` in `face`, `size` pixels large and as narrow as `squeeze`
    /// says, where 1 is its own width.
    pub(super) fn compose(
        &mut self,
        face: FaceIndex,
        text: &str,
        style: Style,
        size: f32,
        squeeze: f32,
    ) -> Option<Drawn> {
        let (mut glyphs, advance) = self.place(face, text, style, size);
        for at in &mut glyphs {
            at.x *= squeeze;
        }
        let images = self.images(face, &glyphs, style, size, squeeze);
        Some(Drawn {
            raster: Raster::over(&images)?,
            advance,
        })
    }

    /// Where each glyph of `text` goes, and how wide they are together.
    fn place(
        &mut self,
        face: FaceIndex,
        text: &str,
        style: Style,
        size: f32,
    ) -> (Vec<Placed>, f32) {
        let script = text
            .chars()
            .map(char::script)
            .find(|script| !matches!(script, Script::Common | Script::Inherited | Script::Unknown));
        let reversed = text
            .chars()
            .any(|c| matches!(c.bidi_class(), BidiClass::R | BidiClass::AL));
        let mut shaper = self
            .shape
            .builder(self.faces[face].font())
            .size(size)
            .script(script.unwrap_or(Script::Latin))
            .direction(if reversed {
                Direction::RightToLeft
            } else {
                Direction::LeftToRight
            })
            .variations([Face::weight(style)])
            .build();
        shaper.add_str(text);
        let (mut placed, mut pen) = (Vec::new(), 0.0);
        shaper.shape_with(|cluster| {
            for glyph in cluster.glyphs {
                placed.push(Placed {
                    glyph: glyph.id,
                    x: pen + glyph.x,
                    y: glyph.y,
                });
                pen += glyph.advance;
            }
        });
        (placed, pen)
    }

    fn images(
        &mut self,
        face: FaceIndex,
        glyphs: &[Placed],
        style: Style,
        size: f32,
        squeeze: f32,
    ) -> Vec<Image> {
        let own = self.primary.contains(&face);
        let face = &self.faces[face];
        let mut scaler = self
            .scale
            .builder(face.font())
            .size(size)
            .hint(true)
            .variations([Face::weight(style)])
            .build();
        let mut render = Render::new(&[Source::Outline, Source::Bitmap(StrikeWith::BestFit)]);
        render.format(Format::Alpha);
        if face.is_thin_for(style) {
            render.embolden(size / 24.0);
        }
        // Only the terminal's own family is slanted: most scripts have no
        // italics.
        let lean = if own && style.italic() && !face.is_slanted() {
            Transform::skew(Angle::from_degrees(12.0), Angle::ZERO)
        } else {
            Transform::IDENTITY
        };
        render.transform(Some(lean.then(&Transform::scale(squeeze, 1.0))));
        glyphs
            .iter()
            .filter_map(|at| {
                let (x, y) = (at.x.floor(), at.y.floor());
                render.offset(Vector::new(at.x - x, at.y - y));
                let mut image = render.render(&mut scaler, at.glyph)?;
                let (x, y): (i32, i32) = (x.nearest(), y.nearest());
                image.placement.left += x;
                image.placement.top += y;
                Some(image)
            })
            .collect()
    }
}

impl Raster {
    /// `images` drawn over each other, or `None` when there are none.
    fn over(images: &[Image]) -> Option<Self> {
        let places = || images.iter().map(|image| image.placement);
        let side = |length: u32| -> i32 { length.nearest() };
        let left = places().map(|at| at.left).min()?;
        let top = places().map(|at| at.top).max()?;
        let right = places().map(|at| at.left + side(at.width)).max()?;
        let bottom = places().map(|at| at.top - side(at.height)).min()?;
        let (width, height) = (left.abs_diff(right), top.abs_diff(bottom));
        let mut alpha = vec![0_u8; width as usize * height as usize];
        for image in images.iter().filter(|image| image.placement.width > 0) {
            let at = image.placement;
            let (x, y) = (left.abs_diff(at.left), top.abs_diff(at.top));
            for (row, line) in image.data.chunks_exact(at.width as usize).enumerate() {
                let start = (y as usize + row) * width as usize + x as usize;
                for (under, over) in alpha[start..].iter_mut().zip(line) {
                    *under = (*under).max(*over);
                }
            }
        }
        Some(Self {
            left,
            top,
            width,
            height,
            alpha,
        })
    }
}
