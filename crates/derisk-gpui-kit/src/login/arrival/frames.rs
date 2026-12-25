//! What one frame of the arrival, or of the exit, looks like.

use derisk_motion::{DOT, RING_RADIUS, RING_WIDTH, StartupFrame, arc, plymouth_line};
use gpui::{Bounds, Hsla, Pixels, Point, point, px};

use super::{Arrival, Brush};

impl Arrival {
    /// Plymouth's line closing into the dot, `share` of the way.
    pub(super) fn collapse(
        brush: &mut Brush,
        bounds: Bounds<Pixels>,
        share: f32,
        (ground, accent): (Hsla, Hsla),
    ) {
        brush.cover(bounds, ground);
        let (w, h) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
        let [x, y, lw, lh] = plymouth_line(w, h);
        let line = (x + lw / 2.0, y + lh / 2.0);
        let at = (
            line.0 + (w / 2.0 - line.0) * share,
            line.1 + (h / 2.0 - line.1) * share,
        );
        // It closes on its length a little behind its height, so it is
        // round before it is small.
        let (sw, sh) = (
            lw + (DOT - lw) * share,
            lh + (DOT - lh) * (share * 1.15).min(1.0),
        );
        let centre = point(bounds.origin.x + px(at.0), bounds.origin.y + px(at.1));
        brush.rounded(centre, sw, sh, sw.min(sh) / 2.0, accent);
    }

    /// One frame of the startup animation over `bounds`.
    pub(super) fn startup(
        brush: &mut Brush,
        bounds: Bounds<Pixels>,
        frame: StartupFrame,
        (ground, accent): (Hsla, Hsla),
        landing: Option<Bounds<Pixels>>,
    ) {
        let centre = bounds.center();
        let corner = f32::from(bounds.size.width).hypot(f32::from(bounds.size.height)) / 2.0;
        let iris = frame.reveal.radius(corner);
        if iris <= 0.0 {
            brush.cover(bounds, ground);
        } else if iris.is_finite() && iris < corner + 2.0 {
            // Everything outside the iris: a ring out past the corners.
            let outer = corner + 2.0;
            brush.ring(
                centre,
                f32::midpoint(iris, outer),
                outer - iris,
                1.0,
                ground,
            );
        }
        if frame.cover > 0.0 {
            brush.cover(bounds, ground.opacity(frame.cover));
        }
        if frame.sweep > 0.0 {
            brush.ring(centre, RING_RADIUS, RING_WIDTH, frame.sweep, accent);
        }
        if frame.bloom > 0.0 && iris.is_finite() {
            let width = RING_WIDTH + 6.0 * frame.bloom;
            brush.ring(
                centre,
                iris,
                width,
                1.0,
                accent.opacity(1.0 - 0.6 * frame.bloom),
            );
        }
        if frame.open < 1.0 {
            Self::dot(brush, centre, frame, accent, landing);
        }
    }

    /// The dot on its way to the field, and opening into its outline.
    fn dot(
        brush: &mut Brush,
        centre: Point<Pixels>,
        frame: StartupFrame,
        accent: Hsla,
        landing: Option<Bounds<Pixels>>,
    ) {
        let target = landing.map_or(centre, |field| field.center());
        let (x, y) = arc(
            (f32::from(centre.x), f32::from(centre.y)),
            (f32::from(target.x), f32::from(target.y)),
            frame.flight,
            -0.18,
        );
        let to = landing.map_or((DOT, DOT), |f| {
            (
                f32::from(f.size.width) + 6.0,
                f32::from(f.size.height) + 6.0,
            )
        });
        let width = (DOT + (to.0 - DOT) * frame.open) * frame.dot_scale;
        let height = (DOT + (to.1 - DOT) * frame.open) * frame.dot_scale;
        brush.rounded(
            point(px(x), px(y)),
            width,
            height,
            DOT,
            accent.opacity(1.0 - frame.open),
        );
    }
}
