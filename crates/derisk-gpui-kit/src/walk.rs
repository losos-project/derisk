//! Walking a window's buttons with the keys.

use gpui::{
    App, Div, FocusHandle, InteractiveElement as _, IntoElement, ParentElement as _, ScrollHandle,
    Styled as _, Subscription, Window, div,
};

/// Tab and the arrows move the focus from one button of a window to the
/// next; GPUI presses the focused one for Enter and Space.
pub struct Walk;

impl Walk {
    /// Has `window` follow them for as long as what this returns is kept.
    /// Escape lets go of the focus.
    pub fn follow(window: &Window, cx: &mut App) -> Subscription {
        Self::by(window, cx, |key, window, cx| {
            match key {
                "left" | "up" => window.focus_prev(cx),
                "right" | "down" => window.focus_next(cx),
                "escape" => window.blur(cx),
                _ => return false,
            }
            true
        })
    }

    /// The same by Tab alone, in a window where the arrows move through
    /// text and Escape closes it.
    pub fn with_tab(window: &Window, cx: &mut App) -> Subscription {
        Self::by(window, cx, |_, _, _| false)
    }

    /// Tab, and the keys that `more` says it took.
    fn by(
        window: &Window,
        cx: &mut App,
        more: fn(&str, &mut Window, &mut App) -> bool,
    ) -> Subscription {
        let own = window.window_handle();
        cx.intercept_keystrokes(move |event, window, cx| {
            // Every window's keys come by here.
            if window.window_handle() != own {
                return;
            }
            match event.keystroke.key.as_str() {
                "tab" if event.keystroke.modifiers.shift => window.focus_prev(cx),
                "tab" => window.focus_next(cx),
                key if more(key, window, cx) => {}
                _ => return,
            }
            cx.stop_propagation();
        })
    }
}

/// The buttons in a scroll area, which follows the keys from one to the
/// next.
#[derive(Default)]
pub struct Stops {
    handles: Vec<FocusHandle>,
    /// The one that had the focus.
    last: Option<usize>,
    /// What the scroll area tracks.
    pub list: ScrollHandle,
}

impl Stops {
    /// Makes room for `count` things, and scrolls to the one the keys moved
    /// to. A click never scrolls: what was clicked would move away from the
    /// pointer.
    pub fn follow(&mut self, count: usize, window: &Window, cx: &App) {
        self.handles.resize_with(count, || cx.focus_handle());
        let focused = |handle: &FocusHandle| handle.contains_focused(window, cx);
        let now = self.handles.iter().position(focused);
        if now != self.last {
            self.last = now;
            if let Some(index) = now.filter(|_| window.last_input_was_keyboard()) {
                self.list.scroll_to_item(index);
            }
        }
    }

    /// Child `index` of the scroll area, holding `button`.
    pub fn hold(&self, index: usize, button: impl IntoElement) -> Div {
        let held = div().flex_none().child(button);
        match self.handles.get(index) {
            Some(handle) => held.track_focus(handle),
            None => held,
        }
    }
}
