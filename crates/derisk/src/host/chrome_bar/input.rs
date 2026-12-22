//! Which window of the GPUI bar the pointer is for.

use derisk::keyboard::Finger;
use mcsapi_compositor::{
    egui::{self, Pos2, Rect},
    smithay_gpui::{Button, Input, WindowId},
};

/// A window of the bar app, where the shell painted it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::host) struct Placed {
    pub(in crate::host) window: WindowId,
    pub(in crate::host) rect: Rect,
    /// A menu's grab: pressing anywhere else closes it.
    pub(in crate::host) grab: bool,
}

/// What the pointer did this frame.
#[derive(Debug, Default)]
pub(in crate::host) struct Pointer {
    pub(in crate::host) at: Option<Pos2>,
    /// Where the left button went down, which a fast pointer has left.
    pub(in crate::host) down: Option<Pos2>,
    pub(in crate::host) pressed: Vec<Button>,
    pub(in crate::host) released: Vec<Button>,
    pub(in crate::host) scroll: (f32, f32),
}

impl Pointer {
    /// What the pointer did in the chrome this frame.
    pub(in crate::host) fn of(input: &egui::InputState) -> Self {
        let buttons = [
            (egui::PointerButton::Primary, Button::Left),
            (egui::PointerButton::Secondary, Button::Right),
            (egui::PointerButton::Middle, Button::Middle),
        ];
        let taken = |changed: fn(&egui::PointerState, egui::PointerButton) -> bool| {
            buttons
                .iter()
                .filter(|(held, _)| changed(&input.pointer, *held))
                .map(|(_, button)| *button)
                .collect()
        };
        let down = input.events.iter().rev().find_map(|event| match event {
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: true,
                ..
            } => Some(*pos),
            _ => None,
        });
        Self {
            at: input.pointer.latest_pos(),
            down,
            pressed: taken(egui::PointerState::button_pressed),
            released: taken(egui::PointerState::button_released),
            scroll: (input.smooth_scroll_delta.x, input.smooth_scroll_delta.y),
        }
    }

    /// It as a finger on something that is `down` pixels lower than usual.
    pub(in crate::host) fn finger(&self, down: f32) -> Finger {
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
pub(in crate::host) enum Tell {
    Input(WindowId, Input),
    Close(WindowId),
}

/// Follows the pointer across the bar's windows: the one under it gets the
/// motion, a press that starts in one keeps the pointer until it ends, and a
/// press outside every window while a menu is open closes the menu.
#[derive(Debug, Default)]
pub(in crate::host) struct Router {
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
    pub(in crate::host) fn owns(&self, placed: &[Placed], at: Pos2) -> bool {
        self.held.is_some() || placed.iter().any(|w| w.grab || w.rect.contains(at))
    }

    /// What `pointer` means for the windows `placed`, bottom to top.
    pub(in crate::host) fn route(&mut self, placed: &[Placed], pointer: &Pointer) -> Vec<Tell> {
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
