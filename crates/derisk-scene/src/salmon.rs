//! The salmon's frames, turned to where it swims.

use std::f32::consts::TAU;

use image::{RgbaImage, imageops::FilterType};

/// A picture as rows of straight-alpha RGBA bytes.
#[derive(Clone, Debug)]
pub struct Pixels {
    /// Its width and height.
    pub side: u32,
    /// Four bytes a pixel.
    pub rgba: Vec<u8>,
}

/// Twelve frames of one stroke of the tail, from the website's front page.
pub struct Salmon {
    frames: Vec<RgbaImage>,
}

impl Salmon {
    /// How many frames a stroke has.
    pub const FRAMES: u32 = 12;
    /// How much of its length it is tall.
    const TALL: f32 = 227.0 / 501.0;
    /// How far the shadow falls, in the salmon's length.
    const SHADOW: (f32, f32) = (0.035, 0.045);

    /// The frames `length` pixels long.
    ///
    /// # Errors
    ///
    /// When the picture built in cannot be read.
    pub fn new(length: u32) -> Result<Self, String> {
        let strip = include_bytes!("../art/salmon.webp");
        let strip = image::load_from_memory_with_format(strip, image::ImageFormat::WebP)
            .map_err(|error| error.to_string())?
            .into_rgba8();
        let (wide, tall) = (strip.width(), strip.height() / Self::FRAMES);
        let height = (length as f32 * Self::TALL).round() as u32;
        let frames = (0..Self::FRAMES).map(|i| {
            let frame = image::imageops::crop_imm(&strip, 0, i * tall, wide, tall);
            image::imageops::resize(&frame.to_image(), length, height, FilterType::Triangle)
        });
        Ok(Self {
            frames: frames.collect(),
        })
    }

    /// Frame `beat` with the nose turned to `angle`, on a clear square as
    /// wide as the salmon is long. Turned to the left it is mirrored, so it
    /// never swims on its back.
    #[must_use]
    pub fn turned(&self, beat: u32, angle: f32, shadow: bool) -> Pixels {
        let frame = &self.frames[(beat % Self::FRAMES) as usize];
        let length = frame.width() as f32;
        let side = frame.width() + (length * Self::SHADOW.1).ceil() as u32 * 2;
        let turned = Turned::new(frame, angle, side as f32 / 2.0);
        let (dx, dy) = (length * Self::SHADOW.0, length * Self::SHADOW.1);
        let mut rgba = Vec::with_capacity((side * side * 4) as usize);
        for y in 0..side {
            for x in 0..side {
                let (x, y) = (x as f32, y as f32);
                let [r, g, b, a] = turned.at(x, y);
                let under = if shadow {
                    turned.at(x - dx, y - dy)[3] * 0.3
                } else {
                    0.0
                };
                let alpha = a + under * (1.0 - a);
                let over = if alpha > 0.0 { a / alpha } else { 0.0 };
                rgba.extend([r * over, g * over, b * over, alpha * 255.0].map(|v| v as u8));
            }
        }
        Pixels { side, rgba }
    }
}

/// A frame seen through a turn.
struct Turned<'a> {
    frame: &'a RgbaImage,
    cos: f32,
    sin: f32,
    flip: f32,
    middle: f32,
}

impl<'a> Turned<'a> {
    fn new(frame: &'a RgbaImage, angle: f32, middle: f32) -> Self {
        let (sin, cos) = (angle % TAU).sin_cos();
        let flip = if cos < -0.02 { -1.0 } else { 1.0 };
        Self {
            frame,
            cos,
            sin,
            flip,
            middle,
        }
    }

    /// The colour at a point of the turned picture, from the four pixels
    /// around it, weighed by how solid they are; the alpha is 0 to 1.
    fn at(&self, x: f32, y: f32) -> [f32; 4] {
        let (x, y) = (x - self.middle, y - self.middle);
        let along = x * self.cos + y * self.sin + self.frame.width() as f32 / 2.0;
        let across = (y * self.cos - x * self.sin) * self.flip + self.frame.height() as f32 / 2.0;
        let (left, top) = (along.floor(), across.floor());
        let (fx, fy) = (along - left, across - top);
        let mut sum = [0.0; 4];
        for (dx, dy, weight) in [
            (0.0, 0.0, (1.0 - fx) * (1.0 - fy)),
            (1.0, 0.0, fx * (1.0 - fy)),
            (0.0, 1.0, (1.0 - fx) * fy),
            (1.0, 1.0, fx * fy),
        ] {
            let (px, py) = (left + dx, top + dy);
            if px < 0.0 || py < 0.0 {
                continue;
            }
            let Some(pixel) = self.frame.get_pixel_checked(px as u32, py as u32) else {
                continue;
            };
            let solid = f32::from(pixel[3]) / 255.0 * weight;
            for (part, value) in sum.iter_mut().zip([pixel[0], pixel[1], pixel[2]]) {
                *part += f32::from(value) * solid;
            }
            sum[3] += solid;
        }
        let [r, g, b, a] = sum;
        let whole = if a > 0.0 { a } else { 1.0 };
        [r / whole, g / whole, b / whole, a]
    }
}
