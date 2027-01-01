//! Which window of the GPUI bar the pointer is for.

use derisk_keyboard::Finger;
use mcsapi_compositor::{
    canvas::{self, Frame, Pos2, Rect},
    smithay_gpui::{Button, Input, WindowId},
};

/// A window of the bar app, where the shell painted it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Placed {
    pub(crate) window: WindowId,
    pub(crate) rect: Rect,
    /// A menu's grab: pressing anywhere else closes it.
    pub(crate) grab: bool,
}

/// What the pointer did this frame.
#[derive(Debug, Default)]
pub(crate) struct Pointer {
    pub(crate) at: Option<Pos2>,
    /// Where the left button went down, which a fast pointer has left.
    pub(crate) down: Option<Pos2>,
    pub(crate) pressed: Vec<Button>,
    pub(crate) released: Vec<Button>,
    pub(crate) scroll: (f32, f32),
}

impl Pointer {
    /// What the pointer did in the chrome this frame.
    pub(crate) fn of(frame: &Frame) -> Self {
        let buttons = |down| {
            let changed = frame.buttons(down);
            changed.map(|(button, _)| Self::button(button)).collect()
        };
        let left = |(button, at)| (button == canvas::Button::Left).then_some(at);
        let scrolled = frame.scrolled();
        Self {
            at: frame.pointer,
            down: frame.buttons(true).filter_map(left).last(),
            pressed: buttons(true),
            released: buttons(false),
            scroll: (scrolled.x, scrolled.y),
        }
    }

    fn button(button: canvas::Button) -> Button {
        match button {
            canvas::Button::Left => Button::Left,
            canvas::Button::Right => Button::Right,
            canvas::Button::Middle => Button::Middle,
        }
    }

    /// It as a finger on something that is `down` pixels lower than usual.
    pub(crate) fn finger(&self, down: f32) -> Finger {
        let place = |at: Pos2| (at.x, at.y - down);
        Finger {
            at: self.at.map(place),
            pressed: self.down.map(place),
            released: self.released.contains(&Button::Left),
        }
    }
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
    held: Option<WindowId>,
    swallowed: bool,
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

    /// What `pointer` means for the windows `placed`, bottom to top.
    pub(crate) fn route(&mut self, placed: &[Placed], pointer: &Pointer) -> Vec<Tell> {
        let mut out = Vec::new();
        let hit = pointer
            .at
            .and_then(|at| placed.iter().rev().find(|w| w.rect.contains(at)));
        let target = self.held.or(hit.map(|w| w.window));
        if self.over != target {
            // GPUI keeps what was hovered last until it moves off that.
            let off = [Self::AWAY, Input::Left];
            let left = self.over.map(|w| off.map(|input| Tell::Input(w, input)));
            out.extend(left.into_iter().flatten());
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
