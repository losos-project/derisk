//! Walking a window's buttons with the keys.

use gpui::{App, Subscription, Window};

/// Tab and the arrows move the focus from one button of a window to the
/// next; GPUI presses the focused one for Enter and Space.
pub struct Walk;

impl Walk {
    /// Has `window` follow them for as long as what this returns is kept.
    /// Escape lets go of the focus.
    pub fn follow(window: &Window, cx: &mut App) -> Subscription {
        let own = window.window_handle();
        cx.intercept_keystrokes(move |event, window, cx| {
            // Every window's keys come by here.
            if window.window_handle() != own {
                return;
            }
            match event.keystroke.key.as_str() {
                "tab" if event.keystroke.modifiers.shift => window.focus_prev(cx),
                "left" | "up" => window.focus_prev(cx),
                "tab" | "right" | "down" => window.focus_next(cx),
                "escape" => window.blur(cx),
                _ => return,
            }
            cx.stop_propagation();
        })
    }
}
