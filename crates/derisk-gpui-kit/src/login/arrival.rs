//! The login screen's arrival and its exit into the session: Plymouth's
//! line closes into the dot, the dot sweeps its ring and blooms open into
//! the screen, then flies into the field; signing in folds the field back
//! into the dot and closes the screen round it.
//!
//! The timelines are `derisk-motion`'s, the same ones the shell samples.

use std::time::{Duration, Instant};

use derisk_motion::{
    DOT, LoginAnimation, LoginFrame, RING_RADIUS, RING_WIDTH, StartupFrame, arc, plymouth_line,
};
use gpui::{
    AnyElement, Bounds, Hsla, IntoElement, Pixels, Point, Rgba, Styled, Window, canvas, point, px,
};
use mcsapi_theme::{Color, Theme};

use super::{brush::Brush, probe::Probe};

/// One run of the animation: the arrival from `started`, and the exit
/// from `left` once the session is on its way.
#[derive(Clone, Debug)]
pub struct Arrival {
    started: Instant,
    left: Option<Instant>,
    field: Probe,
}

pub(super) fn colour(color: Color) -> Hsla {
    let [r, g, b, a] = color.to_f32();
    Rgba { r, g, b, a }.into()
}

impl Arrival {
    /// An arrival starting now, landing on whatever `field` shows.
    #[must_use]
    pub fn new(field: Probe) -> Self {
        Self {
            started: Instant::now(),
            left: None,
            field,
        }
    }

    /// Starts the exit, once.
    pub fn leave(&mut self) {
        self.left.get_or_insert_with(Instant::now);
    }

    /// Whether the exit has been started.
    #[must_use]
    pub fn leaving(&self) -> bool {
        self.left.is_some()
    }

    /// Whether the exit is over: the screen has closed round the dot.
    #[must_use]
    pub fn left(&self) -> bool {
        self.since_leaving() >= LoginAnimation::LEAVE_MS
    }

    /// Whether anything moves on the screen now.
    #[must_use]
    pub fn moving(&self) -> bool {
        self.leaving() || !LoginAnimation.arrived(self.elapsed_ms())
    }

    fn elapsed_ms(&self) -> u32 {
        u32::try_from(self.started.elapsed().as_millis()).unwrap_or(u32::MAX)
    }

    fn since_leaving(&self) -> f32 {
        self.left.map_or(0.0, |at| {
            at.elapsed().min(Duration::from_mins(1)).as_secs_f32() * 1000.0
        })
    }

    /// The animation as an element over the whole window, empty once the
    /// arrival is over and while no exit has started.
    #[must_use]
    pub fn element(&self, theme: &Theme) -> AnyElement {
        let this = self.clone();
        let theme = theme.clone();
        canvas(
            |_, _, _| (),
            move |bounds, (), window, _| this.paint(bounds, &theme, window),
        )
        .absolute()
        .size_full()
        .into_any_element()
    }

    fn paint(&self, bounds: Bounds<Pixels>, theme: &Theme, window: &mut Window) {
        let mut brush = Brush::new(window);
        let ground = colour(theme.palette.background);
        let accent = colour(theme.palette.accent);
        let landing = self.field.bounds();
        if self.leaving() {
            let frame = LoginAnimation.leaving(self.since_leaving());
            Self::startup(&mut brush, bounds, frame, (ground, accent), landing);
            return;
        }
        match LoginAnimation.frame(self.elapsed_ms()) {
            LoginFrame::Collapse(c) => Self::collapse(&mut brush, bounds, c, (ground, accent)),
            LoginFrame::Startup(frame) if frame.done => {}
            LoginFrame::Startup(frame) => {
                Self::startup(&mut brush, bounds, frame, (ground, accent), landing);
            }
        }
    }

    /// Plymouth's line closing into the dot, `c` of the way.
    fn collapse(brush: &mut Brush, bounds: Bounds<Pixels>, c: f32, (ground, accent): (Hsla, Hsla)) {
        brush.cover(bounds, ground);
        let (w, h) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
        let [x, y, lw, lh] = plymouth_line(w, h);
        let line = (x + lw / 2.0, y + lh / 2.0);
        let at = (
            line.0 + (w / 2.0 - line.0) * c,
            line.1 + (h / 2.0 - line.1) * c,
        );
        // It closes on its length a little behind its height, so it is
        // round before it is small.
        let (sw, sh) = (lw + (DOT - lw) * c, lh + (DOT - lh) * (c * 1.15).min(1.0));
        let centre = point(bounds.origin.x + px(at.0), bounds.origin.y + px(at.1));
        brush.rounded(centre, sw, sh, sw.min(sh) / 2.0, accent);
    }

    /// One frame of the startup animation over `bounds`.
    fn startup(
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
