//! Going back with a finger drawn in from an edge, and the arrow that says
//! so.

use derisk_actions::action::Action;
use derisk_nearest::Nearest;
use derisk_shell::shell::Edge;
use derisk_shell_ui::ui::to_rect;
use mcsapi_compositor::{
    Command, Hold, Input, Keysym, Modifiers,
    canvas::{Canvas, Id, Order, Pos2, Rect, Stroke, StrokeKind, Vec2},
};

use crate::Session;

impl Session {
    /// How large the arrow's disc is.
    const fn disc() -> f32 {
        40.0
    }

    /// Whether a press at `from`, now at `to`, waits for whether it becomes a
    /// swipe from the edge. None does while something asks for an answer.
    pub(crate) fn hold_press(&mut self, from: (i32, i32), to: (i32, i32)) -> Hold {
        if self.lock.is_locked()
            || self.dialog_open()
            || self.shell.pending_confirmation().is_some()
            || !self.startup_done()
        {
            return Hold::Give;
        }
        match self.shell.edge_press(from, to) {
            Edge::Waits => Hold::Wait,
            Edge::Passes => Hold::Give,
            Edge::Swiped(swipe) => {
                self.shell.set_swipe(Some(swipe));
                Hold::Take
            }
        }
    }

    /// Ends the swipe under way, which goes back if it came far enough.
    /// Returns whether there was one.
    pub(crate) fn swipe_ends(&mut self) -> bool {
        let Some(swipe) = self.shell.swipe() else {
            return false;
        };
        self.shell.set_swipe(None);
        self.redraw = true;
        if swipe.goes_back() {
            self.dispatch(vec![Action::Back]);
        }
        true
    }

    /// Presses the key that goes back, which browsers and file managers know,
    /// in the focused window.
    pub(crate) fn press_back(&mut self) {
        self.commands.push(Command::Input(Input::Key {
            sym: Keysym::XF86_Back,
            mods: Modifiers::default(),
        }));
    }

    /// Draws the arrow that comes in with the finger, and is filled once
    /// letting go goes back.
    pub(super) fn edge_chrome(&self, canvas: &Canvas) {
        let Some(swipe) = self.shell.swipe() else {
            return;
        };
        let screen = to_rect(self.shell.output());
        let size = Self::disc();
        // It is half out of the screen at first, and a little inside at last.
        let reach = size * 1.25 * swipe.done() - size / 2.0;
        let x = if swipe.from_left() {
            screen.left() + reach
        } else {
            screen.right() - reach
        };
        let height: f32 = swipe.height().nearest();
        let disc = Rect::from_center_size(Pos2::new(x, height), Vec2::new(size, size));
        let (theme, goes) = (self.ui.theme, swipe.goes_back());
        let (fill, ink) = if goes {
            (theme.accent, theme.background)
        } else {
            (theme.surface, theme.foreground)
        };
        let _ = canvas.sense(Id::new("derisk-back"), Order::Tooltip, disc);
        let painter = canvas.painter(Order::Tooltip);
        painter.rect_filled(disc, size / 2.0, fill);
        let line = Stroke::new(1.0, theme.border);
        painter.rect_stroke(disc, size / 2.0, line, StrokeKind::Inside);
        let arrow = [(3.0, -6.0), (-3.0, 0.0), (3.0, 6.0)];
        let arrow = arrow.map(|(right, down)| disc.center() + Vec2::new(right, down));
        painter.line(arrow.to_vec(), Stroke::new(2.0, ink));
    }
}
