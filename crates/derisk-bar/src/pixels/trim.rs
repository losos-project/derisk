//! What of a picture there is something to see in.

use std::ops::Range;

use super::Pixels;

/// The rectangle around what shows.
pub(super) struct Extent {
    pub(super) across: Range<usize>,
    pub(super) down: Range<usize>,
}

impl Pixels {
    /// The rectangle around the pixels whose alpha is at least `alpha`;
    /// `None` when there are none.
    pub(super) fn extent(&self, alpha: u8) -> Option<Extent> {
        let width = usize::try_from(self.width).ok()?.max(1);
        let shows = self.pixels().enumerate();
        let mut shows = shows.filter(|(_, pixel)| pixel[3] >= alpha);
        let (first, _) = shows.next()?;
        let (x, y) = (first % width, first / width);
        let start = Extent {
            across: x..x + 1,
            down: y..y + 1,
        };
        Some(shows.fold(start, |extent, (index, _)| {
            let (x, y) = (index % width, index / width);
            Extent {
                across: extent.across.start.min(x)..extent.across.end.max(x + 1),
                down: extent.down.start.min(y)..extent.down.end.max(y + 1),
            }
        }))
    }

    /// The square around what shows, a twelfth of its side wider on each
    /// side, so that it is drawn as large as other icons.
    pub(super) fn trimmed(self) -> Self {
        /// Fainter than this is not taken for a part of it.
        const FAINT: u8 = 96;
        let Some(extent) = self.extent(FAINT) else {
            return self;
        };
        let width = extent.across.end - extent.across.start;
        let height = extent.down.end - extent.down.start;
        let inside = width.max(height);
        let side = inside + (inside / 12).max(1) * 2;
        let whole = usize::try_from(self.width).unwrap_or_default();
        let pixels = self.rgba.as_chunks::<4>().0;
        // Where a row or column of the square is in the picture, if it is.
        let from =
            |start: usize, long: usize, at: usize| (start + at).checked_sub((side - long) / 2);
        let points = (0..side).flat_map(|y| (0..side).map(move |x| (x, y)));
        let rgba = points.flat_map(|(x, y)| {
            let x = from(extent.across.start, width, x).filter(|x| *x < whole);
            let y = from(extent.down.start, height, y);
            let at = x.zip(y).map(|(x, y)| y * whole + x);
            at.and_then(|at| pixels.get(at)).copied().unwrap_or([0; 4])
        });
        let rgba = rgba.collect();
        let side = u32::try_from(side).unwrap_or_default();
        Self::from_rgba(side, side, rgba).unwrap_or(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 24 by 24 picture that shows in columns 10 to 14 of rows `down`.
    fn picture(down: Range<usize>) -> Pixels {
        let points = (0..24).flat_map(|y| (0..24).map(move |x| (x, y)));
        let shows = |(x, y)| (10..14).contains(&x) && down.contains(&y);
        let rgba = points.flat_map(|at| [255, 255, 255, if shows(at) { 255 } else { 0 }]);
        Pixels::from_rgba(24, 24, rgba.collect()).unwrap()
    }

    #[test]
    fn a_small_sign_gets_a_square_of_its_own() {
        let small = picture(4..16).trimmed();
        assert_eq!((small.width, small.height), (14, 14));
        let extent = small.extent(255).unwrap();
        assert_eq!((extent.across, extent.down), (5..9, 1..13));
    }

    #[test]
    fn a_sign_at_the_edge_has_room_beyond_it() {
        let tall = picture(0..24).trimmed();
        assert_eq!((tall.width, tall.height), (28, 28));
        assert_eq!(tall.extent(255).unwrap().down, 2..26);
    }

    #[test]
    fn nothing_is_not_trimmed() {
        let empty = picture(0..0);
        assert_eq!(empty.clone().trimmed(), empty);
    }
}
