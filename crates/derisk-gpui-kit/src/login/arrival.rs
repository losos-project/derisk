//! The login screen's arrival and its exit into the session: Plymouth's
//! line closes into the dot, the dot sweeps its ring and blooms open into
//! the screen, then flies into the field; signing in folds the field back
//! into the dot and closes the screen round it.
//!
//! The timelines are `derisk-motion`'s, the same ones the shell samples.

mod frames;

use std::time::{Duration, Instant};

use derisk_motion::{LoginAnimation, LoginFrame};
use gpui::{AnyElement, Bounds, Hsla, IntoElement, Pixels, Rgba, Styled, Window, canvas};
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
}
