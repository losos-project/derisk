//! The Keyboard & pointer page.

use derisk_words::t;
use gpui::{AnyElement, Context};

use crate::{SettingsWindow, dial::Dial};

impl SettingsWindow {
    pub(super) fn input(&mut self, cx: &mut Context<Self>) -> AnyElement {
        #[cfg(not(target_family = "wasm"))]
        let mut rows = self.layout_rows(cx);
        #[cfg(target_family = "wasm")]
        let mut rows = Vec::new();
        let i = self.app.settings.input;
        rows.extend([
            self.row(
                t!("Scrolling"),
                Self::check(
                    cx,
                    "natural",
                    t!("Natural scrolling"),
                    i.natural_scroll,
                    |s, on| {
                        s.input.natural_scroll = on;
                    },
                ),
            ),
            self.row(
                t!("Touchpad"),
                Self::check(cx, "tap", t!("Tap to click"), i.tap_to_click, |s, on| {
                    s.input.tap_to_click = on;
                }),
            ),
            self.row(
                t!("Repeat delay"),
                self.dial(
                    cx,
                    Dial::new("delay", f32::from(i.repeat_delay_ms), 100.0, 1000.0)
                        .suffix(t!("ms")),
                    |s, v| s.input.repeat_delay_ms = Dial::whole(v),
                ),
            ),
            self.row(
                t!("Repeat rate"),
                self.dial(
                    cx,
                    Dial::new("rate", f32::from(i.repeat_rate), 1.0, 60.0).suffix("/s"),
                    |s, v| s.input.repeat_rate = Dial::whole(v),
                ),
            ),
        ]);
        Self::rows(rows)
    }
}
