//! Drawing a glyph as an alpha mask, shrunk when it is too big for its
//! cells.

use derisk_nearest::Nearest;
use swash::{
    scale::{Render, Source, StrikeWith},
    zeno::{Angle, Format, Transform},
};

use super::{Fonts, Raster, face::FaceIndex};

impl Fonts {
    /// Rasterises `glyph` of `face`. With `fit` (the width of the cells the
    /// character may cover), a glyph wider than that or taller than the cell
    /// is scaled down until it fits and centred in that width.
    pub fn rasterize(&mut self, face: FaceIndex, glyph: u16, fit: Option<u32>) -> Option<Raster> {
        let raster = self.render(face, glyph, self.size)?;
        let Some(width) = fit else {
            return Some(raster);
        };
        let height = u32::from(self.cell.height);
        // Italics and a few letters lean a pixel or two past their cell in
        // every monospace font; only a real overflow is worth shrinking.
        let slack = u32::from(self.cell.width / 6).max(1);
        let too_wide = raster.width > width + slack;
        let too_tall = raster.height > height + 1;
        if !too_wide && !too_tall {
            return Some(raster);
        }
        let part = |room: u32, side: u32| -> f32 {
            let (room, side): (f32, f32) = (room.nearest(), side.nearest());
            room / side
        };
        let factor = part(width, raster.width)
            .min(part(height, raster.height))
            .min(1.0);
        let mut fitted = self.render(face, glyph, self.size * factor)?;
        // Centre across the cells, and on the cell's middle vertically, the
        // way Nerd Fonts' own Mono builds place a shrunk icon.
        let (room, wide): (i32, i32) = (width.nearest(), fitted.width.nearest());
        fitted.left = (room - wide) / 2;
        let middle = self.cell.baseline - i32::from(self.cell.height / 2);
        let half: i32 = (fitted.height / 2).nearest();
        fitted.top = middle + half;
        Some(fitted)
    }

    fn render(&mut self, face: FaceIndex, glyph: u16, size: f32) -> Option<Raster> {
        let face = &self.faces[face];
        let synthetic = face.synthetic;
        let mut scaler = self
            .scale
            .builder(face.font())
            .size(size)
            .hint(true)
            .build();
        let mut render = Render::new(&[Source::Outline, Source::Bitmap(StrikeWith::BestFit)]);
        render.format(Format::Alpha);
        if let Some(style) = synthetic {
            if style.bold() {
                render.embolden(size / 24.0);
            }
            if style.italic() {
                render.transform(Some(Transform::skew(
                    Angle::from_degrees(12.0),
                    Angle::ZERO,
                )));
            }
        }
        let image = render.render(&mut scaler, glyph)?;
        Some(Raster {
            left: image.placement.left,
            top: image.placement.top,
            width: image.placement.width,
            height: image.placement.height,
            alpha: image.data,
        })
    }
}
