//! The calendar without a pointer: Tab goes from button to button, and on
//! the days the arrows, Page Up, Page Down and Home choose one.

use derisk_calendar::Days;
use gpui::{Context, Subscription, Window};

use super::CalendarView;

impl CalendarView {
    /// Has `window` follow the keys for as long as what this returns is kept.
    pub(super) fn follow(window: &Window, cx: &mut Context<Self>) -> Subscription {
        let own = window.window_handle();
        let view = cx.weak_entity();
        cx.intercept_keystrokes(move |event, window, cx| {
            // Every window's keys come by here.
            if window.window_handle() != own {
                return;
            }
            let key = event.keystroke.key.as_str();
            let moved = view.update(cx, |this, cx| {
                this.days.is_focused(window) && this.walk(key, cx)
            });
            if !moved.unwrap_or(false) {
                match key {
                    "tab" if event.keystroke.modifiers.shift => window.focus_prev(cx),
                    "left" | "up" => window.focus_prev(cx),
                    "tab" | "right" | "down" => window.focus_next(cx),
                    _ => return,
                }
            }
            cx.stop_propagation();
        })
    }

    /// Chooses the day `key` leads to, if it leads to one.
    fn walk(&mut self, key: &str, cx: &mut Context<Self>) -> bool {
        let chosen = self.chosen;
        let day = match key {
            "left" => chosen.pred_opt(),
            "right" => chosen.succ_opt(),
            "up" => chosen.checked_sub_days(Days::new(7)),
            "down" => chosen.checked_add_days(Days::new(7)),
            "home" => Some(self.today),
            "pageup" => {
                self.turn(-1, cx);
                None
            }
            "pagedown" => {
                self.turn(1, cx);
                None
            }
            _ => return false,
        };
        if let Some(day) = day {
            self.choose(day, cx);
        }
        true
    }
}
