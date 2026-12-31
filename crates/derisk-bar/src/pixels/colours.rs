//! The colours of an icon, and what they say of how it is drawn.

use std::collections::HashMap;

use super::Pixels;

/// How an icon is drawn, which says what of it makes the shape.
#[derive(Clone, Copy)]
pub(super) enum Drawn {
    /// In one colour, or close to it: its outline is all there is.
    Flat,
    /// As a sign on a disc or a tile of another colour, as most chat apps'
    /// are. The sign is the shape: with the tile it would be a blob.
    OnTile,
    /// In several colours, which stay apart as strong and weak.
    Shaded,
}

/// What the pixels that show have in common.
pub(super) struct Colours {
    /// Their usual colour, or their tile's.
    main: [u8; 3],
    /// How far from it the furthest are, but for a few.
    far: u8,
    pub(super) drawn: Drawn,
}

impl Colours {
    /// Pixels closer than this are the same colour, but for a gradient.
    const NEAR: u8 = 48;
    /// A sign is at least this far from the colour of its tile.
    const SIGN: u8 = 96;
    /// The part of the alpha from which on a pixel shows its colour.
    const SOLID: u8 = 160;

    /// `None` when hardly anything of `icon` shows.
    pub(super) fn of(icon: &Pixels) -> Option<Self> {
        let solid: Vec<[u8; 4]> = icon
            .pixels()
            .filter(|pixel| pixel[3] >= Self::SOLID)
            .collect();
        if let Some((main, far)) = Self::tile(icon, &solid) {
            let drawn = Drawn::OnTile;
            return Some(Self { main, far, drawn });
        }
        let main = Self::usual(&solid)?;
        let far = Self::far(main, &solid);
        let drawn = if far < Self::NEAR {
            Drawn::Flat
        } else {
            Drawn::Shaded
        };
        Some(Self { main, far, drawn })
    }

    /// The colour of the tile `icon` is a sign on, and how far the sign's is
    /// from it: most of the edge has it, and a quarter of all.
    fn tile(icon: &Pixels, solid: &[[u8; 4]]) -> Option<([u8; 3], u8)> {
        if !Self::fills(icon, solid.len()) {
            return None;
        }
        let edge = Self::edge(icon);
        let main = Self::usual(&edge)?;
        let part = |pixels: &[[u8; 4]]| {
            let near = pixels
                .iter()
                .filter(|pixel| Self::between(main, **pixel) < Self::NEAR);
            near.count() * 100 / pixels.len().max(1)
        };
        let far = Self::far(main, solid);
        (far >= Self::SIGN && part(&edge) >= 60 && part(solid) >= 25).then_some((main, far))
    }

    /// The colour most of `pixels` have, or nearly.
    fn usual(pixels: &[[u8; 4]]) -> Option<[u8; 3]> {
        // The sums of those in each of 512 parts of all colours.
        let mut alike: HashMap<[u8; 3], [usize; 4]> = HashMap::new();
        for &[r, g, b, _] in pixels {
            let sums = alike.entry([r, g, b].map(|part| part >> 5)).or_default();
            for (sum, part) in sums.iter_mut().zip([r, g, b, 1]) {
                *sum += usize::from(part);
            }
        }
        let (_, [r, g, b, count]) = alike
            .into_iter()
            .max_by_key(|(part, sums)| (sums[3], *part))?;
        Some([r, g, b].map(|sum| u8::try_from(sum / count).unwrap_or(u8::MAX)))
    }

    /// How far from `main` the furthest of `pixels` are, but for one in 64,
    /// which may be a stray.
    fn far(main: [u8; 3], pixels: &[[u8; 4]]) -> u8 {
        let away = pixels.iter().map(|pixel| Self::between(main, *pixel));
        let mut away: Vec<u8> = away.collect();
        away.sort_unstable();
        let strays = (away.len() / 64).max(1);
        let far = away.len().checked_sub(strays).and_then(|at| away.get(at));
        far.copied().unwrap_or_default()
    }

    /// The furthest two colours are apart in any channel.
    fn between([r, g, b]: [u8; 3], pixel: [u8; 4]) -> u8 {
        let apart = [
            r.abs_diff(pixel[0]),
            g.abs_diff(pixel[1]),
            b.abs_diff(pixel[2]),
        ];
        apart.into_iter().max().unwrap_or(0)
    }

    /// Whether `count` pixels are most of the rectangle around the icon, as
    /// a tile's are, or a disc's: 78 of 100.
    fn fills(icon: &Pixels, count: usize) -> bool {
        icon.extent(Self::SOLID)
            .is_some_and(|extent| count * 100 >= extent.across.len() * extent.down.len() * 72)
    }

    /// The solid pixels beside one that is not, or beside the picture's end.
    fn edge(icon: &Pixels) -> Vec<[u8; 4]> {
        let width = usize::try_from(icon.width).unwrap_or(usize::MAX).max(1);
        let pixels = icon.rgba.as_chunks::<4>().0;
        let solid = |at: Option<usize>| {
            let pixel = at.and_then(|at| pixels.get(at));
            pixel.is_some_and(|pixel| pixel[3] >= Self::SOLID)
        };
        let edge = |at: usize| {
            let (left, right) = (!at.is_multiple_of(width), !(at + 1).is_multiple_of(width));
            !(solid(left.then(|| at.wrapping_sub(1)))
                && solid(right.then_some(at + 1))
                && solid(at.checked_sub(width))
                && solid(at.checked_add(width)))
        };
        let shows = (0..pixels.len()).filter(|at| solid(Some(*at)) && edge(*at));
        shows.map(|at| pixels[at]).collect()
    }

    /// How much of `pixel` the shape has.
    pub(super) fn weigh(&self, pixel: [u8; 4]) -> u8 {
        // What is a sixth of the way is a gradient's or an edge's; what is
        // five sixths of it is the other colour.
        let away = u32::from(Self::between(self.main, pixel)) * 6;
        let far = u32::from(self.far);
        let other = away.saturating_sub(far).min(far * 4) * 255 / (far * 4).max(1);
        let part = match self.drawn {
            Drawn::Flat => 255,
            Drawn::OnTile => other,
            Drawn::Shaded => 255 - other * 3 / 5,
        };
        u8::try_from(u32::from(pixel[3]) * part / 255).unwrap_or(u8::MAX)
    }
}
