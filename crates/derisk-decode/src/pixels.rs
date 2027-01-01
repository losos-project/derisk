//! How the decoding process hands a picture over: its width, its height and
//! its channels, each four bytes with the least first, then red, green, blue
//! and, with four channels, how opaque it is, for each pixel.

use std::io::{self, Read, Write};

use image::{DynamicImage, RgbImage, RgbaImage};

use crate::Fault;

/// A picture on its way between the two processes.
pub(crate) struct Pixels;

impl Pixels {
    /// The longest side taken, in pixels.
    pub(crate) const fn longest() -> u32 {
        16_384
    }

    /// Writes `picture` to `out`, with what shows through it if anything does.
    pub(crate) fn write(picture: DynamicImage, out: &mut impl Write) -> io::Result<()> {
        let see_through = picture.color().has_alpha();
        let channels: u32 = if see_through { 4 } else { 3 };
        for number in [picture.width(), picture.height(), channels] {
            out.write_all(&number.to_le_bytes())?;
        }
        if see_through {
            out.write_all(picture.into_rgba8().as_raw())?;
        } else {
            out.write_all(picture.into_rgb8().as_raw())?;
        }
        out.flush()
    }

    /// Reads a picture from `answer`, and trusts none of it.
    pub(crate) fn read(answer: &mut impl Read) -> Result<DynamicImage, Fault> {
        let [width, height] = [Self::side(answer)?, Self::side(answer)?];
        let channels = Self::side(answer)?;
        if !matches!(channels, 3 | 4) {
            return Err(Fault::Damaged);
        }
        let size = u64::from(width) * u64::from(height) * u64::from(channels);
        let mut raw = Vec::new();
        // One more than there should be, to see that it ends there.
        answer.take(size + 1).read_to_end(&mut raw)?;
        if u64::try_from(raw.len()) != Ok(size) {
            return Err(Fault::Damaged);
        }
        let picture = if channels == 4 {
            RgbaImage::from_raw(width, height, raw).map(DynamicImage::from)
        } else {
            RgbImage::from_raw(width, height, raw).map(DynamicImage::from)
        };
        picture.ok_or(Fault::Damaged)
    }

    fn side(answer: &mut impl Read) -> Result<u32, Fault> {
        let mut bytes = [0; 4];
        answer.read_exact(&mut bytes).map_err(|_| Fault::Damaged)?;
        let side = u32::from_le_bytes(bytes);
        let fits = (1..=Self::longest()).contains(&side);
        fits.then_some(side).ok_or(Fault::Damaged)
    }
}

#[cfg(test)]
mod tests;
