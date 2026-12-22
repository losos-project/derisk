//! The valley behind the ladder: the light, the ridges and the trees.

use std::fmt::Write as _;

use crate::{
    Brand, Colour, Flow, Room,
    ladder::view::View,
    random::Random,
    upriver::{Land, Works},
};

impl View {
    /// The three ridges, the furthest first.
    fn ridges(self) -> [Colour; 3] {
        match self.flow {
            Flow::Install => [0.18, 0.13, 0.05].map(|t| Brand::Ground.to(Brand::Accent, t)),
            Flow::Setup => [0.35, 0.62, 0.95].map(|t| Brand::Ink.to(Brand::Accent, t)),
        }
    }

    /// The sky's light, the ridges and the trees behind the ladder.
    pub fn valley(self) -> String {
        let room = self.steps.room;
        let Room { w, h } = room;
        let mut rnd = Random::new(13);
        let mut svg = String::new();
        let light = match self.flow {
            Flow::Install => {
                for _ in 0..70 {
                    let (x, y) = (rnd.next() * w, rnd.next() * h * 0.6);
                    let (r, o) = (rnd.between(0.7, 1.7), rnd.between(0.25, 0.8));
                    let _ = write!(
                        svg,
                        r#"<circle cx="{x}" cy="{y}" r="{r}" fill="{}" opacity="{o}"/>"#,
                        Brand::Ink
                    );
                }
                Brand::Ink
            }
            Flow::Setup => Brand::White,
        };
        let _ = write!(
            svg,
            r#"<circle cx="{}" cy="{}" r="{}" fill="{light}"/>"#,
            w * 0.66,
            h * 0.17,
            h * 0.052
        );
        let [far, middle, near] = self.ridges();
        for (y, height, every, colour) in [
            (0.60, 0.20, 230.0, far),
            (0.72, 0.13, 170.0, middle),
            (0.86, 0.06, 240.0, near),
        ] {
            let ridge = Works::ridge(w, h * y, h * height, every, h, &mut rnd);
            let _ = write!(svg, r#"<path d="{ridge}" fill="{colour}"/>"#);
        }
        let land = match self.flow {
            Flow::Install => Land::Wood,
            Flow::Setup => Land::Dawn,
        };
        for i in 0..26 {
            let x = w * (0.40 + 0.60 * f32::from(i as u8) / 26.0) + rnd.between(-9.0, 9.0);
            let up = ((x / w - 0.44) * 0.62).max(0.0);
            let y = h * (0.90 - up) + rnd.between(-14.0, 26.0);
            svg += &land.plant(x, y, rnd.between(0.8, 1.6), &mut rnd);
        }
        room.svg(&svg)
    }
}
