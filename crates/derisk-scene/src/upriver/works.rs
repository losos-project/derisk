//! What stands in the river: its bed, the fork, the spring and the mountain
//! it runs under.

use std::fmt::Write as _;

use derisk_nearest::Nearest;

use crate::{Brand, random::Random};

/// The river `river` wide, as SVG.
#[derive(Clone, Copy, Debug)]
pub struct Works {
    /// How wide the river is.
    pub river: f32,
}

impl Works {
    fn stroke(d: &str, width: f32, colour: impl std::fmt::Display, opacity: f32) -> String {
        format!(
            r#"<path d="{d}" fill="none" stroke="{colour}" stroke-width="{width}" opacity="{opacity}"/>"#
        )
    }

    /// The bed and the lighter middle along `main`, and beside it `side`.
    pub fn flow(self, main: &str, side: &str) -> String {
        let river = self.river;
        let water = |t| Brand::Ground.to(Brand::Accent, t);
        let mut svg = String::new();
        if !side.is_empty() {
            svg += &Self::stroke(side, river * 0.82, Brand::Ground, 0.16);
        }
        svg += &Self::stroke(main, river + 34.0, Brand::Ground, 0.16);
        for (t, wide, narrow) in [(0.34, 1.0, 0.7), (0.62, 0.8, 0.56), (0.86, 0.42, 0.26)] {
            if !side.is_empty() {
                svg += &Self::stroke(side, river * narrow, water(t), 1.0);
            }
            svg += &Self::stroke(main, river * wide, water(t), 1.0);
        }
        svg
    }

    /// A second channel, leaving the river at `top` and back at `foot`.
    pub fn channel(self, x: f32, top: f32, foot: f32) -> String {
        let (middle, side) = (f32::midpoint(top, foot), x + self.river * 1.05);
        format!(
            "M{x} {top}C{x} {} {side} {} {side} {middle}S{x} {} {x} {foot}",
            top + 120.0,
            top + 60.0,
            foot - 120.0
        )
    }

    /// The round pool the river ends in, with roe in its gravel.
    pub fn spring(self, x: f32, y: f32, rnd: &mut Random) -> String {
        let mut svg = String::new();
        for (size, t) in [(0.95, 0.34), (0.84, 0.62), (0.55, 0.86)] {
            let colour = Brand::Ground.to(Brand::Accent, t);
            let _ = write!(
                svg,
                r#"<circle cx="{x}" cy="{y}" r="{}" fill="{colour}"/>"#,
                self.river * size
            );
        }
        for _ in 0..46 {
            let (turn, out) = (rnd.next() * std::f32::consts::TAU, rnd.next().sqrt());
            let out = out * self.river * 0.62;
            let ex = x + turn.cos() * out;
            let ey = y + self.river * 0.2 + turn.sin() * out * 0.75;
            let _ = write!(
                svg,
                r#"<circle cx="{ex}" cy="{ey}" r="11" fill="{}"/><circle cx="{}" cy="{}" r="4.5" fill="{}"/><circle cx="{}" cy="{}" r="3" fill="{}"/>"#,
                Brand::Rose,
                ex + 3.0,
                ey + 2.0,
                Brand::Rose.to(Brand::Ground, 0.35),
                ex - 4.0,
                ey - 4.0,
                Brand::Ink,
            );
        }
        svg
    }

    /// A line of peaks across the map at `y`, down to `foot`.
    pub fn ridge(
        width: f32,
        y: f32,
        height: f32,
        every: f32,
        foot: f32,
        rnd: &mut Random,
    ) -> String {
        let count = (width / every).ceil();
        let mut d = format!("M0 {y}");
        let peaks: u16 = count.nearest();
        for i in 1..=peaks {
            let (peak, dip) = (
                (f32::from(i) - 0.5) * width / count,
                f32::from(i) * width / count,
            );
            let (up, down) = (height * rnd.between(0.5, 1.5), height * rnd.next() * 0.3);
            let _ = write!(d, "L{peak} {}L{dip} {}", y - up, y - down);
        }
        format!("{d}V{foot}H0Z")
    }

    /// The way through the mountain between `top` and `foot`, cut open so
    /// the water in it shows, and an arch over each end.
    pub fn tunnel(self, course: &str, top: (f32, f32), foot: (f32, f32), width: f32) -> String {
        let river = self.river;
        let water = |t| Brand::Ground.to(Brand::Accent, t);
        let inside = format!(
            r#"<clipPath id="inside"><rect y="{}" width="{width}" height="{}"/></clipPath><g clip-path="url(#inside)">{}{}{}</g>"#,
            top.1,
            foot.1 - top.1,
            Self::stroke(course, river * 1.12, Brand::Ground, 1.0),
            Self::stroke(course, river * 0.8, water(0.22), 1.0),
            Self::stroke(course, river * 0.42, water(0.34), 1.0),
        );
        let arch = |(x, y): (f32, f32), up: f32| {
            let r = river * 0.62;
            let sweep = u8::from(up > 0.0);
            let d = format!(
                "M{} 0V{}a{r} {} 0 0 {sweep} {} 0V0",
                -r,
                -40.0 * up,
                river * 0.5,
                2.0 * r
            );
            format!(
                r#"<g transform="translate({x} {y})"><path d="{d}Z" fill="{}"/><path d="{d}" fill="none" stroke="{}" stroke-width="12"/></g>"#,
                Brand::Ground,
                Brand::Muted
            )
        };
        inside + &arch(top, -1.0) + &arch(foot, 1.0)
    }
}
