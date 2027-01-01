//! How the decoding process hands a picture over: its width and height, each
//! four bytes with the least first, then red, green and blue for each pixel.

use std::io::{self, Read, Write};

use image::RgbImage;

use crate::Fault;

/// A picture on its way between the two processes.
pub(crate) struct Pixels;

impl Pixels {
    /// The longest side taken, in pixels.
    pub(crate) const fn longest() -> u32 {
        16_384
    }

    /// Writes `picture` to `out`.
    pub(crate) fn write(picture: &RgbImage, out: &mut impl Write) -> io::Result<()> {
        out.write_all(&picture.width().to_le_bytes())?;
        out.write_all(&picture.height().to_le_bytes())?;
        out.write_all(picture.as_raw())?;
        out.flush()
    }

    /// Reads a picture from `answer`, and trusts none of it.
    pub(crate) fn read(answer: &mut impl Read) -> Result<RgbImage, Fault> {
        let [width, height] = [Self::side(answer)?, Self::side(answer)?];
        let size = u64::from(width) * u64::from(height) * 3;
        let mut rgb = Vec::new();
        // One more than there should be, to see that it ends there.
        answer.take(size + 1).read_to_end(&mut rgb)?;
        if u64::try_from(rgb.len()) != Ok(size) {
            return Err(Fault::Damaged);
        }
        RgbImage::from_raw(width, height, rgb).ok_or(Fault::Damaged)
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
