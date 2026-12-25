//! The screen going dark: dimmed while nobody uses the session, and shut into
//! a line before it ends.

use mcsapi_canvas::{Canvas, Color32, Order, Rect, Vec2};

use super::{ShellUi, around, to_rect};
use crate::motion;
use derisk_motion::{ease, f};
use derisk_shell::shell::Shell;

/// How thick the line the screen shuts into is.
const SHUT_LINE: f32 = 4.0;

impl ShellUi {
    /// Fades the screen when nobody used the session for a while, over a
    /// second and over the chrome as well, until the next key or pointer
    /// movement.
    pub(super) fn dim(&mut self, canvas: &Canvas, shell: &Shell) {
        let target = if shell.dimmed { 1.0 } else { 0.0 };
        if self.dim != target {
            let step = canvas.frame().step;
            self.dim += (target - self.dim).clamp(-step, step);
            canvas.request_repaint();
        }
        if self.dim > 0.0 {
            let black = Color32::from_black_alpha((self.dim * 170.0) as u8);
            let screen = to_rect(shell.output());
            canvas.painter(Order::Top).rect_filled(screen, 0, black);
        }
    }

    /// Shuts the screen into the boot screen's line, as the film's phone
    /// does, before the session ends: the host holds a power off, reboot or
    /// log out until [`ShellUi::has_shut`].
    pub fn shut_down(&mut self) {
        self.shutting.get_or_insert(None);
    }

    /// Whether the screen has shut since [`ShellUi::shut_down`].
    #[must_use]
    pub fn has_shut(&self) -> bool {
        self.shut
    }

    /// Opens the screen again, when the session did not end after all.
    pub fn open_up(&mut self) {
        self.shutting = None;
        self.shut = false;
    }

    /// The screen presses into a 4 pixel bar from top and bottom (16
    /// frames, expo-in) as what it showed fades (the first 13), turning to
    /// the accent once it is nearly a bar; from the 10th frame the bar
    /// narrows to 300 pixels (16 frames).
    pub(super) fn shutter(&mut self, canvas: &Canvas, shell: &Shell) {
        let Some(started) = self.shutting else {
            return;
        };
        let at = started.unwrap_or_else(|| motion::now(canvas));
        self.shutting = Some(Some(at));
        let pressed = motion::since(canvas, at, f(16), ease::IN);
        let faded = motion::since(canvas, at, f(16) * 0.8, ease::SMOOTH);
        let narrowed = motion::since(canvas, at + f64::from(f(10)), f(16), ease::SMOOTH);
        self.shut = narrowed >= 1.0;
        let screen = to_rect(shell.output());
        let bar = Rect::from_center_size(
            screen.center(),
            Vec2::new(
                screen.width() + (300.0 - screen.width()) * narrowed,
                screen.height() + (SHUT_LINE - screen.height()) * pressed,
            ),
        );
        let painter = canvas.painter(Order::Top);
        let ground = self.theme.background;
        for side in around(screen, bar) {
            painter.rect_filled(side, 0, ground);
        }
        let teal = ((pressed - 0.7) / 0.3).clamp(0.0, 1.0);
        let fill = self.theme.surface.lerp_to_gamma(self.theme.accent, teal);
        painter.rect_filled(bar, SHUT_LINE / 2.0 * pressed, fill.gamma_multiply(faded));
    }
}
