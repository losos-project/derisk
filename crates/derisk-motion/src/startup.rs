//! The startup animation's timeline.

use derisk_nearest::Nearest;

use crate::{ease, f, hit_pulse, progress};

/// The dot's diameter, as the boot left it.
pub const DOT: f32 = 40.0;
/// The radius of the ring the dot sweeps before the bloom.
pub const RING_RADIUS: f32 = 150.0;
/// The ring's stroke.
pub const RING_WIDTH: f32 = 5.0;

/// The startup timeline, in ms from the session's first frame (the film's
/// second act, from its drop).
mod at {
    use super::f;

    /// The ring sweeps round the dot.
    pub const SWEEP: (f32, f32) = (0.0, f(54));
    /// The ring blooms open into the desktop.
    pub const BLOOM: (f32, f32) = (f(60), f(90));
    /// The top bar slides in.
    pub const BAR: (f32, f32) = (f(90), f(114));
    /// The dot flies into the search button.
    pub const FLIGHT: (f32, f32) = (f(90), f(120));
    /// It opens into the button's focus ring.
    pub const OPEN: (f32, f32) = (f(118), f(132));
}

/// How much of the desktop the startup animation shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Reveal {
    /// None of it: only the dot and its ring.
    Hidden,
    /// A circle round the screen's centre, opening from the ring's radius
    /// past the corners as this goes from 0 to 1.
    Iris(f32),
    /// All of it.
    Shown,
}

impl Reveal {
    /// The radius the desktop shows within, when the screen's corners are
    /// `corner` from its centre.
    #[must_use]
    pub fn radius(self, corner: f32) -> f32 {
        match self {
            Self::Hidden => 0.0,
            Self::Iris(t) => RING_RADIUS + (corner + 40.0 - RING_RADIUS) * t,
            Self::Shown => f32::INFINITY,
        }
    }
}

/// What to draw at one instant of the startup animation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StartupFrame {
    /// How much of the desktop shows.
    pub reveal: Reveal,
    /// Opacity of a plain cover over the desktop (the reduced-motion fade).
    pub cover: f32,
    /// How far the ring has swept round the dot, 0–1 (0: none).
    pub sweep: f32,
    /// How far the bloom is, 0–1 (0: not blooming): its ring rides the
    /// iris's edge, widening and fading.
    pub bloom: f32,
    /// The dot's scale: 1 at rest, more on the hit that starts the sweep.
    pub dot_scale: f32,
    /// How far the dot has flown from the screen's centre to the search
    /// field, 0–1.
    pub flight: f32,
    /// How far the dot has opened into the field's focus outline, 0–1; at 1
    /// it is gone.
    pub open: f32,
    /// Opacity of the shell chrome (top bar, windows).
    pub shell_opacity: f32,
    /// Vertical offset, in logical pixels, of the top bar sliding in.
    pub bar_offset: f32,
    /// The animation has finished; the renderer can stop sampling.
    pub done: bool,
}

impl StartupFrame {
    /// The end of the animation: the desktop fully shown, the top bar in place.
    pub const DONE: Self = Self {
        reveal: Reveal::Shown,
        cover: 0.0,
        sweep: 0.0,
        bloom: 0.0,
        dot_scale: 1.0,
        flight: 1.0,
        open: 1.0,
        shell_opacity: 1.0,
        bar_offset: 0.0,
        done: true,
    };
}

/// The startup animation, as the film's desktop arrives: the dot the boot
/// left in the middle of the screen sweeps a ring, the ring blooms open into
/// the desktop, the top bar slides in, and the dot flies into the search
/// field and opens into its focus outline.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StartupAnimation {
    /// Honor the user's reduced-motion preference with a short cross-fade.
    pub reduced_motion: bool,
    /// Top bar height, used for the slide distance.
    pub bar_height: f32,
}

impl StartupAnimation {
    /// Total length in milliseconds.
    #[must_use]
    pub fn duration_ms(&self) -> u32 {
        if self.reduced_motion {
            300
        } else {
            at::OPEN.1.ceil().nearest()
        }
    }

    /// Samples the animation `elapsed_ms` after start.
    #[must_use]
    pub fn frame(&self, elapsed_ms: u32) -> StartupFrame {
        let now: f32 = elapsed_ms.nearest();
        let done = elapsed_ms >= self.duration_ms();
        if self.reduced_motion {
            let t = progress(now, 0.0, 300.0, ease::SMOOTH);
            return StartupFrame {
                cover: 1.0 - t,
                shell_opacity: t,
                done,
                ..StartupFrame::DONE
            };
        }
        let bloom = progress(now, at::BLOOM.0, at::BLOOM.1, ease::IN);
        let blooming = now >= at::BLOOM.0;
        let reveal = if bloom >= 1.0 {
            Reveal::Shown
        } else if blooming {
            Reveal::Iris(bloom)
        } else {
            Reveal::Hidden
        };
        StartupFrame {
            reveal,
            cover: 0.0,
            sweep: if blooming {
                0.0
            } else {
                progress(now, at::SWEEP.0, at::SWEEP.1, ease::SMOOTH)
            },
            bloom: if bloom < 1.0 { bloom } else { 0.0 },
            dot_scale: 1.0 + 0.12 * hit_pulse(now),
            flight: progress(now, at::FLIGHT.0, at::FLIGHT.1, ease::REST),
            open: progress(now, at::OPEN.0, at::OPEN.1, ease::OUT),
            shell_opacity: 1.0,
            bar_offset: -self.bar_height * (1.0 - progress(now, at::BAR.0, at::BAR.1, ease::OUT)),
            done,
        }
    }
}
