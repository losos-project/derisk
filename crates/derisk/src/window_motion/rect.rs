//! The rectangles windows are drawn in on their way, between whole pixels.

use mcsapi::Geometry;

/// How far past the screen's edge a window sliding in starts.
const SLIDE_FROM: f32 = 40.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct RectF {
    pub(super) x: f32,
    y: f32,
    pub(super) w: f32,
    h: f32,
}

impl RectF {
    pub(super) fn of(g: Geometry) -> Self {
        Self {
            x: g.loc.x as f32,
            y: g.loc.y as f32,
            w: g.size.w as f32,
            h: g.size.h as f32,
        }
    }

    pub(super) fn lerp(self, to: Self, t: f32) -> Self {
        let l = |a: f32, b: f32| a + (b - a) * t;
        Self {
            x: l(self.x, to.x),
            y: l(self.y, to.y),
            w: l(self.w, to.w),
            h: l(self.h, to.h),
        }
    }

    pub(super) fn scaled(self, k: f32) -> Self {
        Self {
            x: self.x + self.w * (1.0 - k) / 2.0,
            y: self.y + self.h * (1.0 - k) / 2.0,
            w: self.w * k,
            h: self.h * k,
        }
    }

    pub(super) fn geometry(self) -> Geometry {
        let (x, y) = (self.x.round() as i32, self.y.round() as i32);
        Geometry::new(
            (x, y).into(),
            (
                (self.x + self.w).round() as i32 - x,
                (self.y + self.h).round() as i32 - y,
            )
                .into(),
        )
    }
}

/// Where a window opened into one half of the work area slides in from:
/// just past that edge of the screen, as the film's editor comes in.
pub(super) fn slide_from(frame: Geometry, area: Geometry) -> Option<RectF> {
    let r = RectF::of(frame);
    let right = frame.loc.x + frame.size.w >= area.loc.x + area.size.w;
    let left = frame.loc.x <= area.loc.x;
    match (left, right) {
        (false, true) => Some(RectF {
            x: (area.loc.x + area.size.w) as f32 + SLIDE_FROM,
            ..r
        }),
        (true, false) => Some(RectF {
            x: area.loc.x as f32 - SLIDE_FROM - r.w,
            ..r
        }),
        _ => None,
    }
}
