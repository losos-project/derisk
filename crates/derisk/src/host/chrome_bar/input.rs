//! Which window of the GPUI bar the pointer is for.

use mcsapi_compositor::{
    egui::{Pos2, Rect},
    smithay_gpui::{Button, Input, WindowId},
};

/// A window of the bar app, where the shell painted it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Placed {
    pub(super) window: WindowId,
    pub(super) rect: Rect,
    /// A menu's grab: pressing anywhere else closes it.
    pub(super) grab: bool,
}

/// What the pointer did this frame.
#[derive(Debug, Default)]
pub(super) struct Pointer {
    pub(super) at: Option<Pos2>,
    pub(super) pressed: Vec<Button>,
    pub(super) released: Vec<Button>,
    pub(super) scroll: (f32, f32),
}

/// What to tell the bar app.
#[derive(Debug, PartialEq)]
pub(super) enum Tell {
    Input(WindowId, Input),
    Close(WindowId),
}

/// Follows the pointer across the bar's windows: the one under it gets the
/// motion, a press that starts in one keeps the pointer until it ends, and a
/// press outside every window while a menu is open closes the menu.
#[derive(Debug, Default)]
pub(super) struct Router {
    over: Option<WindowId>,
    held: Option<WindowId>,
    swallowed: bool,
}

impl Router {
    /// Whether the pointer is the bar's: over one of its windows, in a press
    /// that started in one, or anywhere while a menu is open, since a press
    /// elsewhere only closes it.
    pub(super) fn owns(&self, placed: &[Placed], at: Pos2) -> bool {
        self.held.is_some() || placed.iter().any(|w| w.grab || w.rect.contains(at))
    }

    /// What `pointer` means for the windows `placed`, bottom to top.
    pub(super) fn route(&mut self, placed: &[Placed], pointer: &Pointer) -> Vec<Tell> {
        let mut out = Vec::new();
        let hit = pointer
            .at
            .and_then(|at| placed.iter().rev().find(|w| w.rect.contains(at)));
        let target = self.held.or(hit.map(|w| w.window));
        if self.over != target {
            out.extend(self.over.map(|w| Tell::Input(w, Input::Left)));
            self.over = target;
        }
        let origin = |window| {
            placed
                .iter()
                .find(|w| w.window == window)
                .map(|w| w.rect.min)
        };
        if let (Some(window), Some(at)) = (target, pointer.at)
            && let Some(min) = origin(window)
        {
            let local = at - min;
            out.push(Tell::Input(
                window,
                Input::Motion {
                    x: local.x,
                    y: local.y,
                },
            ));
            if hit.is_some() && pointer.scroll != (0.0, 0.0) {
                let (dx, dy) = pointer.scroll;
                out.push(Tell::Input(
                    window,
                    Input::Scroll {
                        dx,
                        dy,
                        lines: false,
                    },
                ));
            }
        }
        // A menu is open: a press that is not on it only closes it, as the
        // press on a menu button that opened it would.
        let menus: Vec<_> = placed.iter().filter(|w| w.grab).collect();
        let on_menu = hit.is_some_and(|w| w.grab);
        for &button in &pointer.pressed {
            if !menus.is_empty() && !on_menu && self.held.is_none() {
                out.extend(menus.iter().map(|w| Tell::Close(w.window)));
                self.swallowed = true;
            } else if let Some(w) = hit {
                self.held.get_or_insert(w.window);
                out.push(Tell::Input(
                    w.window,
                    Input::Button {
                        button,
                        pressed: true,
                    },
                ));
            }
        }
        for &button in &pointer.released {
            if std::mem::take(&mut self.swallowed) {
                continue;
            }
            if let Some(window) = self.held.take().or(hit.map(|w| w.window)) {
                out.push(Tell::Input(
                    window,
                    Input::Button {
                        button,
                        pressed: false,
                    },
                ));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests;
