//! What the pointer did in a frame, as the windows that GPUI draws take it.

use derisk_keyboard::Finger;
use mcsapi_compositor::{
    canvas::{self, Frame, Pos2},
    smithay_gpui::Button,
};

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
