//! Presses on windows.

use mcsapi::WindowId;

use super::{Shell, error::Error, placements::WindowPlacement};
use derisk_actions::action::Effect;
use derisk_geom::geom::{Point, contains};

/// What a pointer press did.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PointerOutcome {
    /// Nothing was under the pointer.
    Desktop,
    /// The press hit a client surface; forward it at these surface-local coordinates.
    Client {
        /// Window.
        window: WindowId,
        /// Surface-local position.
        local: Point,
    },
    /// The shell handled the press (decorations, drag start); `effects` are for the host.
    Handled {
        /// Host work to do.
        effects: Vec<Effect>,
    },
}

/// What a press on a window does.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Press {
    /// It goes to the window's app.
    GoesToApp,
    /// It moves the window, as Super is held.
    MovesWindow,
}

impl Shell {
    /// The topmost window frame under `point`.
    #[must_use]
    pub fn window_at(&self, point: Point) -> Option<WindowPlacement> {
        self.placements()
            .into_iter()
            .rev()
            .find(|p| contains(p.frame, point))
    }

    /// Handles a primary-button press at `point` (logical, output-relative),
    /// which focuses the window under it.
    ///
    /// # Errors
    /// The window under it cannot be focused.
    pub fn pointer_down(&mut self, point: Point, _time_ms: u64) -> Result<PointerOutcome, Error> {
        let Some(hit) = self.window_at(point) else {
            self.snap_assist = None;
            // A monitor with no window there is used from now on.
            self.show_workspace(self.workspace_at(point))?;
            return Ok(PointerOutcome::Desktop);
        };
        let window = hit.window;
        if self.focus(window)? != window {
            // A modal dialog is open over it: the press brings the dialog
            // forward and goes no further.
            return Ok(PointerOutcome::Handled {
                effects: Vec::new(),
            });
        }
        // Wherever on the window it landed.
        if self.press == Press::MovesWindow {
            self.arm_drag(window, hit.frame, point);
            return Ok(PointerOutcome::Handled {
                effects: Vec::new(),
            });
        }
        Ok(PointerOutcome::Client {
            window,
            local: (point.0 - hit.client.loc.x, point.1 - hit.client.loc.y),
        })
    }

    /// Whether Super is held, which turns a press on a window into a move.
    pub fn set_move_modifier(&mut self, held: bool) {
        self.press = if held {
            Press::MovesWindow
        } else {
            Press::GoesToApp
        };
    }

    /// Arms a drag of the focused window from its title in the top bar at
    /// `point`, which then moves with [`Shell::pointer_motion`] as dragging
    /// its title bar did.
    pub fn grab_title(&mut self, point: Point) {
        if let Some(window) = self.focused()
            && let Some(frame) = self.frame_of(window)
        {
            self.arm_drag(window, frame, point);
        }
    }
}
