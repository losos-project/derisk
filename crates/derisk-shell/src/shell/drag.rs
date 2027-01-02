//! Dragging a window, and where it lands.

use mcsapi::{Geometry, WindowId};

use super::{Shell, before::Before, window::Mode};
use derisk_geom::{
    geom::{Point, contains, rect},
    snap::{SnapZone, zone_at},
};
use derisk_nearest::Nearest;

/// Pointer travel, in logical pixels, before a press that moves a window
/// (Super held, or on its title in the top bar) becomes a drag.
pub const DRAG_THRESHOLD: i32 = 6;

/// Where the dragged window would land if released now.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DropTarget {
    /// Stay floating where it is.
    Float,
    /// Snap into a zone; `preview` is the outline to draw.
    Snap {
        /// Zone.
        zone: SnapZone,
        /// Preview frame.
        preview: Geometry,
    },
    /// Rejoin tiling at the position of another tiled window.
    Tile {
        /// Window under the pointer.
        onto: WindowId,
        /// Preview frame.
        preview: Geometry,
    },
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Drag {
    window: WindowId,
    origin: Point,
    grab: Point,
    /// Where the pointer is.
    at: Point,
    started: bool,
    target: DropTarget,
}

impl Drag {
    pub(super) fn is_of(&self, window: WindowId) -> bool {
        self.window == window
    }
}

impl Shell {
    /// The active drag's drop target, for drawing a preview.
    #[must_use]
    pub fn drag_target(&self) -> Option<DropTarget> {
        self.drag.filter(|d| d.started).map(|d| d.target)
    }

    /// The window the pointer is dragging, once the drag has started.
    #[must_use]
    pub fn dragged(&self) -> Option<WindowId> {
        self.drag.filter(|d| d.started).map(|d| d.window)
    }

    /// Arms a drag of `window` from `point`, which keeps its offset from
    /// the frame's corner as the window moves; a point above the frame (on
    /// the top bar) keeps the window hanging below the pointer.
    pub(super) fn arm_drag(&mut self, window: WindowId, frame: Geometry, point: Point) {
        self.drag = Some(Drag {
            window,
            origin: point,
            at: point,
            grab: (point.0 - frame.loc.x, point.1 - frame.loc.y),
            started: false,
            target: DropTarget::Float,
        });
    }

    /// Moves an armed or active drag. Returns the drop target for previewing.
    ///
    /// Like Windows, a snapped, maximized or tiled window detaches into its
    /// restore size on the first real movement, keeping the pointer at the same
    /// relative position across the window.
    pub fn pointer_motion(&mut self, point: Point) -> Option<DropTarget> {
        let mut drag = self.drag?;
        drag.at = point;
        if !drag.started {
            let (dx, dy) = (point.0 - drag.origin.0, point.1 - drag.origin.1);
            if dx.abs().max(dy.abs()) < DRAG_THRESHOLD {
                return None;
            }
            drag.started = true;
            self.snap_assist = None;
            let frame = self.frame_of(drag.window)?;
            let info = &self.windows[&drag.window];
            if !matches!(info.mode, Mode::Floating { .. }) {
                let restore = info.restore.unwrap_or_else(|| self.default_float());
                let scale = |grab: i32, from: i32, to: i32| -> i32 {
                    let ratio = f64::from(grab) / f64::from(from.max(1));
                    (ratio * f64::from(to)).nearest()
                };
                // A title grabbed in the top bar can be off to one side of
                // its window: the window then comes out centred on the
                // pointer.
                let gx = if (0..frame.size.w).contains(&drag.grab.0) {
                    scale(drag.grab.0, frame.size.w, restore.size.w)
                } else {
                    restore.size.w / 2
                };
                // From the top bar the pointer is above the window, and
                // stays the same distance above it.
                let gy = if drag.grab.1 < 0 {
                    drag.grab.1
                } else {
                    scale(drag.grab.1, frame.size.h, restore.size.h)
                };
                drag.grab = (gx, gy);
            }
        }
        let size = if let Mode::Floating { frame } = self.windows[&drag.window].mode {
            (frame.w, frame.h)
        } else {
            let restore = self.windows[&drag.window]
                .restore
                .unwrap_or_else(|| self.default_float());
            (restore.size.w, restore.size.h)
        };
        // Its top stays below the top bar: with no title bar to hold, a
        // window pushed up past it by Super+drag would hide its top edge.
        let area = self.work_area_at(point);
        let top = (point.1 - drag.grab.1).max(area.loc.y);
        let frame = rect(point.0 - drag.grab.0, top, size.0, size.1);
        let info = self.windows.get_mut(&drag.window)?;
        info.mode = Mode::Floating {
            frame: frame.into(),
        };
        info.before = Before::default();
        self.raise(drag.window);

        drag.target =
            if let Some(zone) = zone_at(point, area, self.profile.snap) {
                DropTarget::Snap {
                    zone,
                    preview: zone.geometry(area, self.profile.gap),
                }
            } else if let Some(under) = self.placements().into_iter().rev().find(|p| {
                p.window != drag.window && p.mode == Mode::Tiled && contains(p.frame, point)
            }) {
                DropTarget::Tile {
                    onto: under.window,
                    preview: under.frame,
                }
            } else {
                DropTarget::Float
            };
        self.drag = Some(drag);
        Some(drag.target)
    }

    /// Ends a drag, applying its drop target. Returns it if a drag happened.
    pub fn pointer_up(&mut self) -> Option<DropTarget> {
        let drag = self.drag.take().filter(|d| d.started)?;
        let window = drag.window;
        if let Mode::Floating { frame } = self.windows.get(&window)?.mode {
            self.windows.get_mut(&window)?.restore = Some(frame.into());
        }
        let here = self.workspace_at(drag.at);
        if self.workspace_of(window) != Some(here) {
            // Its frame is where it was dropped already.
            self.desktop.move_window(window, here).ok()?;
            self.focus(window).ok()?;
        }
        match drag.target {
            DropTarget::Float => {}
            DropTarget::Snap { zone, .. } => {
                self.snap(window, zone).ok()?;
            }
            DropTarget::Tile { onto, .. } => {
                let main = self.desktop.active().windows().next();
                self.windows.get_mut(&window)?.mode = Mode::Tiled;
                if main == Some(onto) {
                    self.desktop.focus(window).ok()?;
                    self.desktop.promote_focused();
                }
            }
        }
        Some(drag.target)
    }
}
