//! Which window of the GPUI bar the pointer is for.

use mcsapi_compositor::{
    canvas::{Pos2, Rect, Vec2},
    smithay_gpui::{Input, WindowId},
};

pub(crate) use super::pointer::Pointer;

/// A window of the bar app, where the shell painted it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Placed {
    pub(crate) window: WindowId,
    pub(crate) rect: Rect,
    /// A menu's grab: pressing anywhere else closes it.
    pub(crate) grab: bool,
}

/// What to tell the bar app.
#[derive(Debug, PartialEq)]
pub(crate) enum Tell {
    Input(WindowId, Input),
    Close(WindowId),
}

/// Follows the pointer across the bar's windows: the one under it gets the
/// motion, a press that starts in one keeps the pointer until it ends, and a
/// press outside every window while a menu is open closes the menu.
#[derive(Debug, Default)]
pub(crate) struct Router {
    over: Option<WindowId>,
    /// How large that window was, whose parts stand elsewhere when it grows.
    size: Option<Vec2>,
    held: Option<WindowId>,
    swallowed: bool,
    /// Where in the window it is over the pointer was last said to be. GPUI
    /// draws again for every motion, so one that rests is told once.
    rests: Option<Pos2>,
}

impl Router {
    /// Nowhere in a window.
    const AWAY: Input = Input::Motion { x: -1.0, y: -1.0 };

    /// Whether the pointer is the bar's: over one of its windows, in a press
    /// that started in one, or anywhere while a menu is open, since a press
    /// elsewhere only closes it.
    pub(crate) fn owns(&self, placed: &[Placed], at: Pos2) -> bool {
        self.held.is_some() || placed.iter().any(|w| w.grab || w.rect.contains(at))
    }

    /// Closes every menu among `placed`.
    pub(crate) fn fold(placed: &[Placed]) -> impl Iterator<Item = Tell> {
        let menus = placed.iter().filter(|w| w.grab);
        menus.map(|w| Tell::Close(w.window))
    }

    /// What `pointer` means for the windows `placed`, bottom to top. A press
    /// that has moved on within the frame is told where it was made.
    pub(crate) fn route(&mut self, placed: &[Placed], pointer: &Pointer) -> Vec<Tell> {
        let moved = |down: &Pos2| pointer.at.is_some_and(|at| at != *down);
        let Some(down) = pointer.down.filter(moved) else {
            return self.follow(placed, pointer);
        };
        let press = Pointer {
            at: Some(down),
            pressed: pointer.pressed.clone(),
            ..Pointer::default()
        };
        let rest = Pointer {
            at: pointer.at,
            released: pointer.released.clone(),
            scroll: pointer.scroll,
            ..Pointer::default()
        };
        let mut tells = self.follow(placed, &press);
        tells.extend(self.follow(placed, &rest));
        tells
    }

    fn follow(&mut self, placed: &[Placed], pointer: &Pointer) -> Vec<Tell> {
        let mut out = Vec::new();
        let hit = pointer
            .at
            .and_then(|at| placed.iter().rev().find(|w| w.rect.contains(at)));
        let target = self.held.or(hit.map(|w| w.window));
        let sized = target.and_then(|window| placed.iter().find(|w| w.window == window));
        let size = sized.map(|w| w.rect.size());
        let grown = self.size.is_some() && self.size != size && self.held.is_none();
        self.size = size;
        if self.over != target || grown {
            // GPUI keeps what was hovered last until it moves off that.
            let off = [Self::AWAY, Input::Left];
            let left = self.over.map(|w| off.map(|input| Tell::Input(w, input)));
            out.extend(left.into_iter().flatten());
            self.over = target;
            self.rests = None;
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
            let (x, y) = (local.x, local.y);
            if self.rests.replace(Pos2::new(x, y)) != Some(Pos2::new(x, y)) {
                out.push(Tell::Input(window, Input::Motion { x, y }));
            }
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
        let menu = placed.iter().any(|w| w.grab);
        let on_menu = hit.is_some_and(|w| w.grab);
        for &button in &pointer.pressed {
            if menu && !on_menu && self.held.is_none() {
                out.extend(Self::fold(placed));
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
