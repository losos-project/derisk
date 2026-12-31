//! An icon's shape: what is left of it to draw in one colour.

use super::{
    Pixels,
    colours::{Colours, Drawn},
};

impl Pixels {
    /// The icon's shape, white, with all there is to see in its alpha: a
    /// sign without the disc it is on, else the outline, with what is in
    /// other colours weaker.
    #[must_use]
    pub fn shape(&self) -> Self {
        let colours = Colours::of(self);
        let weigh = |pixel: [u8; 4]| match &colours {
            Some(colours) => colours.weigh(pixel),
            None => pixel[3],
        };
        let shape = Self {
            width: self.width,
            height: self.height,
            rgba: self
                .pixels()
                .flat_map(|pixel| [255, 255, 255, weigh(pixel)])
                .collect(),
        };
        match colours {
            // Without its tile it would be the smallest icon of all.
            Some(Colours {
                drawn: Drawn::OnTile,
                ..
            }) => shape.trimmed(),
            _ => shape,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BLUE: [u8; 4] = [0, 136, 204, 255];
    const WHITE: [u8; 4] = [255, 255, 255, 255];
    const RED: [u8; 4] = [220, 30, 30, 255];

    /// A 40 pixel icon coloured by how far a pixel is from the middle.
    fn icon(at: impl Fn(f64, f64) -> [u8; 4]) -> Pixels {
        let side = (0..40).map(|n| f64::from(n) - 19.5);
        let rows = side.clone().flat_map(|y| side.clone().map(move |x| (x, y)));
        let rgba = rows.flat_map(|(x, y)| at(x, y)).collect();
        Pixels::from_rgba(40, 40, rgba).unwrap()
    }

    /// The alpha of the shape's pixel at column `x` of the middle row.
    fn middle(shape: &Pixels, x: usize) -> u8 {
        shape.rgba[(20 * 40 + x) * 4 + 3]
    }

    #[test]
    fn an_icon_in_one_colour_keeps_its_outline() {
        let ring = icon(|x, y| if x.hypot(y) > 10.0 { RED } else { [0; 4] });
        let shape = ring.shape();
        assert_eq!((middle(&shape, 2), middle(&shape, 20)), (255, 0));
        assert!(shape.pixels().all(|pixel| pixel[..3] == [255; 3]));
    }

    #[test]
    fn a_sign_leaves_the_disc_it_is_on() {
        let chat = icon(|x, y| match x.hypot(y) {
            far if far > 19.5 => [0; 4],
            far if far > 8.0 => BLUE,
            _ => WHITE,
        });
        let shape = chat.shape();
        // The sign, 16 pixels across, in a square of its own.
        assert_eq!((shape.width, shape.height), (18, 18));
        assert_eq!(shape.rgba[(9 * 18 + 9) * 4 + 3], 255);
        assert_eq!(shape.rgba[3], 0);
    }

    #[test]
    fn a_sign_larger_than_what_shows_of_its_disc_is_still_the_sign() {
        let bubble = icon(|x, y| match x.hypot(y) {
            far if far > 19.5 => [0; 4],
            far if far > 14.5 => BLUE,
            _ => WHITE,
        });
        let shape = bubble.shape();
        assert_eq!((shape.width, shape.height), (32, 32));
        assert_eq!(shape.rgba[(16 * 32 + 16) * 4 + 3], 255);
    }

    #[test]
    fn a_dot_on_an_icon_stays() {
        let unread = icon(|x, y| match (x.hypot(y), x) {
            (far, _) if far > 6.0 && far < 12.0 => WHITE,
            (_, x) if x > 14.0 && y > 0.0 => RED,
            _ => [0; 4],
        });
        let shape = unread.shape();
        assert_eq!(middle(&shape, 11), 255);
        assert_eq!(middle(&shape, 36), 102);
    }

    #[test]
    fn a_plain_disc_is_a_disc() {
        let disc = icon(|x, y| if x.hypot(y) < 19.0 { BLUE } else { [0; 4] });
        assert_eq!(middle(&disc.shape(), 20), 255);
    }

    #[test]
    fn an_empty_icon_has_an_empty_shape() {
        assert_eq!(Pixels::default().shape(), Pixels::default());
        assert!(icon(|_, _| [0; 4]).shape().pixels().all(|p| p[3] == 0));
    }
}
