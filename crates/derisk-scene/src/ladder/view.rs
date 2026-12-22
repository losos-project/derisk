//! The ladder's concrete and the water over it, as SVG.

use std::fmt::Write as _;

use crate::{Brand, Colour, Flow, ladder::steps::Steps};

/// Draws them for one flow: installed at night, set up as it gets light.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub steps: Steps,
    pub flow: Flow,
}

impl View {
    /// The sky, which is also what the words are written on.
    pub fn sky(flow: Flow) -> Colour {
        match flow {
            Flow::Install => Brand::Ground.to(Brand::Accent, 0.09),
            Flow::Setup => Brand::Ink.to(Brand::Stripe, 0.42),
        }
    }

    /// The concrete, lit and in the shade.
    fn concrete(self) -> [Colour; 2] {
        match self.flow {
            Flow::Install => [
                Brand::Line.to(Brand::Muted, 0.28),
                Brand::Line.to(Brand::Muted, 0.08),
            ],
            Flow::Setup => [
                Brand::Muted.to(Brand::Ink, 0.45),
                Brand::Muted.to(Brand::Line, 0.12),
            ],
        }
    }

    /// The steps themselves and the lock's back wall.
    pub fn stairs(self) -> String {
        let room = self.steps.room;
        let [lit, shade] = self.concrete();
        let mut svg = String::new();
        for i in 1..=Steps::lock() {
            let pool = self.steps.pool(i);
            let foot = pool.y + pool.h;
            let _ = write!(
                svg,
                r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{shade}"/><rect x="{}" y="{foot}" width="{}" height="6" fill="{lit}"/>"#,
                pool.x - 7.0,
                pool.y + 5.0,
                pool.w + 14.0,
                room.h - pool.y,
                pool.x - 7.0,
                pool.w + 14.0,
            );
            for seam in 1..3_u8 {
                let _ = write!(
                    svg,
                    r#"<rect x="{}" y="{}" width="2" height="{}" fill="{}" opacity=".22"/>"#,
                    pool.x + pool.w * f32::from(seam) / 3.0,
                    foot + 6.0,
                    room.h - foot,
                    Brand::Ground
                );
            }
        }
        let lock = self.steps.pool(Steps::lock());
        let top = self.steps.top();
        let _ = write!(
            svg,
            r#"<rect x="{}" y="{top}" width="{}" height="{}" fill="{}"/>"#,
            lock.x,
            lock.w,
            lock.y + lock.h - top,
            shade.mix(Brand::Ground.colour(), 0.4)
        );
        for i in 0..=10_u8 {
            let y = crate::Along::mix(lock.y, top, f32::from(i) / 10.0);
            let long = if i % 5 == 0 { 26.0 } else { 14.0 };
            let _ = write!(
                svg,
                r#"<rect x="{}" y="{y}" width="{long}" height="2" fill="{}" opacity=".5"/>"#,
                room.w - long,
                Brand::Ink
            );
        }
        room.svg(&svg)
    }

    /// What stands in front of the salmon: the walls between the pools,
    /// with the water that runs over each.
    pub fn walls(self) -> String {
        let room = self.steps.room;
        let [lit, _] = self.concrete();
        let mut svg = String::new();
        for i in 1..=Steps::lock() {
            let (pool, below) = (self.steps.pool(i), self.steps.pool(i - 1));
            let (x, foot) = (pool.x, below.y + 8.0);
            let _ = write!(
                svg,
                r#"<rect x="{}" y="{}" width="14" height="{}" fill="{lit}"/>"#,
                x - 7.0,
                pool.y + 5.0,
                below.y + below.h.min(room.h * 0.085) - pool.y
            );
            if i < Steps::lock() {
                let _ = write!(
                    svg,
                    r#"<path d="M{} {}H{}C{} {} {} {} {} {foot}H{}C{} {} {} {} {} {}Z" fill="{}" opacity=".9"/>"#,
                    x + 12.0,
                    pool.y,
                    x - 4.0,
                    x - 20.0,
                    pool.y + 4.0,
                    x - 24.0,
                    pool.y + 26.0,
                    x - 26.0,
                    x - 7.0,
                    x - 7.0,
                    pool.y + 26.0,
                    x - 4.0,
                    pool.y + 12.0,
                    x + 12.0,
                    pool.y + 8.0,
                    Brand::Stripe
                );
                for (dx, r) in [(-32.0, 6.0), (-22.0, 8.0), (-11.0, 7.0), (-3.0, 5.0)] {
                    let _ = write!(
                        svg,
                        r#"<circle cx="{}" cy="{}" r="{r}" fill="{}"/>"#,
                        x + dx,
                        foot - 4.0,
                        Brand::Ink
                    );
                }
            }
        }
        room.svg(&svg)
    }
}
