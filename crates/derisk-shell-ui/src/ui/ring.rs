//! The ring around the focused window, and the dot that carries a finished
//! request from the palette to it.

use mcsapi_canvas::{Canvas, Order, Pos2, Stroke, StrokeKind, Vec2};

use super::{ShellUi, to_rect};
use crate::{icons, motion};
use derisk_motion::{DOT, arc, ease, f};
use derisk_shell::shell::{Mode, Shell, WindowPlacement};

/// Width of the accent ring around the focused window, in logical pixels.
pub const FOCUS_RING: f32 = 2.0;

impl ShellUi {
    /// Rings the focused window in the accent, just outside its frame.
    ///
    /// The ring is chrome, drawn above every surface, under the bars and
    /// the palette, so a window above never hides which one has focus. A
    /// window filling the work area has no frame to ring.
    ///
    /// When focus moves to another window its ring traces itself in, as
    /// the film's does: clockwise from the top-left corner, 40 frames,
    /// expo-out.
    pub(super) fn focus_ring(&mut self, canvas: &Canvas, shell: &Shell) {
        let Some(p) = ringed(shell) else {
            return;
        };
        if self.ring.0 != Some(p.window) {
            self.ring = (Some(p.window), motion::now(canvas));
        }
        let traced = motion::since(canvas, self.ring.1, f(40), ease::OUT);
        if traced <= 0.0 {
            return;
        }
        let painter = canvas.painter(Order::Background);
        // A machine's window is ringed in its label, not the accent: the
        // ring is the part of the frame left showing around the surface.
        let colour = shell
            .window_machine(p.window)
            .map_or(self.theme.accent, |m| icons::machine_colour(m.label));
        let stroke = Stroke::new(FOCUS_RING, colour);
        if traced < 1.0 {
            // The stroke's middle line, so it lands where the finished
            // ring is drawn.
            let half = FOCUS_RING / 2.0;
            let line = motion::outline(to_rect(p.frame).expand(half), 0.0, traced);
            painter.line(line, stroke);
            return;
        }
        // Square, like the surface it rings.
        painter.rect_stroke(to_rect(p.frame), 0, stroke, StrokeKind::Outside);
    }

    /// Has the focused window's ring wait for the dot the palette folds
    /// into, until [`ShellUi::relay_from`] sends it off.
    pub fn hold_ring(&mut self, shell: &Shell) {
        if let Some(p) = ringed(shell) {
            self.ring = (Some(p.window), f64::INFINITY);
        }
    }

    /// Sends the dot from `at` to the focused window; the palette began to
    /// fold into it at `since`, on [`motion::now`]'s clock.
    pub fn relay_from(&mut self, since: f64, at: Pos2) {
        self.relay = Some((since, at));
    }

    /// The dot a finished request folded the palette into carries the
    /// result to the focused window, as the film's does: it waits where the
    /// palette was, flies along an arc to the window's top-left corner
    /// (24 to 90 frames after the fold began, settling at rest), and the
    /// window's ring traces in from there (see [`ShellUi::focus_ring`]).
    pub(super) fn relay(&mut self, canvas: &Canvas, shell: &Shell) {
        let Some((at, from)) = self.relay else {
            return;
        };
        let Some(p) = ringed(shell) else {
            self.relay = None;
            return;
        };
        let arrives = at + f64::from(f(90));
        // The ring waits for the dot.
        self.ring = (Some(p.window), arrives);
        let flown = motion::since(canvas, at + f64::from(f(24)), f(66), ease::REST);
        if !motion::enabled(canvas) || motion::now(canvas) >= arrives {
            self.relay = None;
            return;
        }
        let corner = to_rect(p.frame).min + Vec2::new(2.0, 2.0);
        let (x, y) = arc((from.x, from.y), (corner.x, corner.y), flown, 0.16);
        canvas.painter(Order::Foreground).circle_filled(
            Pos2::new(x, y),
            DOT / 2.0,
            self.theme.accent,
        );
    }
}

/// The focused window, when it has a frame to ring: not filling its
/// monitor, or the work area there.
fn ringed(shell: &Shell) -> Option<WindowPlacement> {
    shell
        .placements()
        .into_iter()
        .find(|p| p.focused)
        .filter(|p| p.mode != Mode::Fullscreen && !shell.fills_monitor(p.frame))
}
