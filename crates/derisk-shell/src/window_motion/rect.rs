//! The rectangles windows are drawn in on their way, between whole pixels.

use derisk_geom::geom::rect;
use derisk_nearest::Nearest;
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
    pub(super) fn of(Geometry { loc, size }: Geometry) -> Self {
        let [x, y, w, h] = [loc.x, loc.y, size.w, size.h].map(Nearest::nearest);
        Self { x, y, w, h }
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
        let [left, top, right, bottom]: [i32; 4] =
            [self.x, self.y, self.x + self.w, self.y + self.h].map(|edge| edge.round().nearest());
        rect(left, top, right - left, bottom - top)
    }
}

/// Where a window opened into one half of the work area slides in from:
/// just past that edge of the screen, as the film's editor comes in.
pub(super) fn slide_from(frame: Geometry, area: Geometry) -> Option<RectF> {
    let r = RectF::of(frame);
    let screen = RectF::of(area);
    let right = frame.loc.x + frame.size.w >= area.loc.x + area.size.w;
    let left = frame.loc.x <= area.loc.x;
    match (left, right) {
        (false, true) => Some(RectF {
            x: screen.x + screen.w + SLIDE_FROM,
            ..r
        }),
        (true, false) => Some(RectF {
            x: screen.x - SLIDE_FROM - r.w,
            ..r
        }),
        _ => None,
    }
}
