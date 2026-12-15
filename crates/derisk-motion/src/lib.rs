//! The shell's motion: easing curves, and the startup animation's timeline.
//!
//! The curves and timings are the launch film's (losos-desktop's launch
//! video), so the desktop moves the way the film shows it. The film runs at
//! 60 fps; a length written `f(n)` is n of its frames.
//!
//! Timelines are pure functions of elapsed time, so any renderer (egui, a
//! GLES pass in the compositor, a test) can sample them.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod clock;
mod curves;
mod login;
mod startup;

pub use clock::MotionClock;
pub use curves::{Ease, arc, ease, hit_pulse, progress, stagger};
pub use login::{LoginAnimation, LoginFrame, plymouth_line};
pub use startup::{DOT, RING_RADIUS, RING_WIDTH, Reveal, StartupAnimation, StartupFrame};

/// `n` frames of the film (60 fps) in milliseconds.
pub const fn f(n: u32) -> f32 {
    n as f32 * 1000.0 / 60.0
}
