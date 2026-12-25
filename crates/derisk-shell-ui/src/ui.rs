//! What the shell paints itself, around the windows GPUI draws.
//!
//! The compositor renders three passes per output:
//!
//! 1. [`ShellUi::paint_decorations`] below client surfaces (shadows and
//!    borders).
//! 2. Client surfaces, at [`derisk_shell::shell::WindowPlacement::client`].
//! 3. [`ShellUi::show`] above them: the focus ring, the snap preview and what
//!    is under the top bar; and [`ShellUi::show_last`] above all of the chrome:
//!    the startup animation, the dimmed screen and the screen shutting.
//!
//! The canvas counts in logical compositor pixels.

use mcsapi::{Geometry, WindowId};
use mcsapi_canvas::{Pos2, Rect, Theme, Vec2};
use mcsapi_theme::Tokens;

use derisk_motion::{MotionClock, StartupAnimation};
use derisk_shell::{
    effects::{BlurArea, Look},
    prompt::Prompt,
    shell::Shell,
};

mod background;
mod bar;
mod decorations;
mod frame;
mod places;
mod ring;
mod shutter;
mod startup;

pub use background::paint_wallpaper;
pub use decorations::MACHINE_BORDER;
pub use places::NotificationInput;
pub use ring::FOCUS_RING;
pub use startup::paint_startup;

/// Converts a logical geometry to a rectangle.
#[must_use]
pub fn to_rect(g: Geometry) -> Rect {
    Rect::from_min_size(
        Pos2::new(g.loc.x as f32, g.loc.y as f32),
        Vec2::new(g.size.w as f32, g.size.h as f32),
    )
}

/// What of `whole` is around `hole`: above it, below it and beside it.
pub fn around(whole: Rect, hole: Rect) -> impl Iterator<Item = Rect> {
    let (min, max) = (whole.min, whole.max);
    let sides = [
        Rect::from_min_max(min, Pos2::new(max.x, hole.top())),
        Rect::from_min_max(Pos2::new(min.x, hole.bottom()), max),
        Rect::from_min_max(Pos2::new(min.x, hole.top()), hole.left_bottom()),
        Rect::from_min_max(hole.right_top(), Pos2::new(max.x, hole.bottom())),
    ];
    sides.into_iter().filter(Rect::is_positive)
}

/// Persistent UI state for the shell chrome.
pub struct ShellUi {
    /// Shared colors (from mcsapi).
    pub theme: Theme,
    /// The theme's component tokens, radius and destructive colour
    /// included, for the edges of the windows GPUI draws.
    pub tokens: Tokens,
    /// The startup animation.
    pub startup: StartupAnimation,
    /// The screen shutting into a line before the session ends: asked
    /// for, and since when (ms on [`crate::motion::now`]'s clock).
    shutting: Option<Option<f64>>,
    /// Whether it has shut.
    shut: bool,
    /// How many times as fast as the film the chrome moves, set by the host
    /// from how used to the desktop the person is
    /// ([`derisk_settings_model::familiarity`]).
    pub motion_speed: f32,
    /// The command palette.
    pub palette: Prompt,
    reduced_motion: bool,
    /// The startup animation's time, the session's sped up by
    /// [`ShellUi::motion_speed`], and where it was last frame.
    startup_clock: MotionClock,
    startup_ms: u32,
    look: Look,
    blurs: Vec<BlurArea>,
    /// Where the top bar's search button was drawn last frame.
    search_rect: Option<Rect>,
    /// The rest of the top bar.
    bar: bar::Bar,
    /// Where its overview button was, for the tour to point at.
    overview_rect: Option<Rect>,
    /// The dot a finished request folded the palette into, on its way to
    /// the focused window: when the fold began (ms on [`crate::motion::now`]'s
    /// clock), and where the dot is.
    relay: Option<(f64, Pos2)>,
    /// The window the focus ring is around and when its ring started
    /// tracing in; a newly focused window's ring traces itself in.
    ring: (Option<WindowId>, f64),
    /// Where the notification cards were drawn last frame, for the host to
    /// give them the pointer.
    notification_rects: Vec<Rect>,
    /// How dark the screen of an idle session is by now, 0 to 1.
    dim: f32,
}

impl ShellUi {
    /// Creates UI state; `reduced_motion` shortens the startup animation, as
    /// do the reduce motion setting and low power mode.
    #[must_use]
    pub fn new(shell: &Shell, reduced_motion: bool) -> Self {
        Self {
            theme: Theme::default(),
            tokens: mcsapi_theme::Theme::dark().tokens(),
            startup: StartupAnimation {
                reduced_motion,
                bar_height: shell.profile().top_bar as f32,
            },
            shutting: None,
            shut: false,
            motion_speed: 1.0,
            palette: Prompt::default(),
            reduced_motion,
            startup_clock: MotionClock::default(),
            startup_ms: 0,
            look: shell.look(),
            blurs: Vec::new(),
            search_rect: None,
            bar: bar::Bar::default(),
            overview_rect: None,
            relay: None,
            // What is focused already is ringed from the start.
            ring: (
                shell
                    .placements()
                    .into_iter()
                    .find(|p| p.focused)
                    .map(|p| p.window),
                f64::NEG_INFINITY,
            ),
            notification_rects: Vec::new(),
            dim: 0.0,
        }
    }

    /// Whether the shell animates: not when reduced motion was asked for,
    /// nor when the Look setting (or low power mode) turns animation off.
    #[must_use]
    pub fn animates(&self, shell: &Shell) -> bool {
        !self.reduced_motion && shell.look().animate
    }
}
