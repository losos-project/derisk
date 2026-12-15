//! The Top bar page.

use derisk_settings::BarPosition;
use gpui::{AnyElement, Context, ParentElement, Styled, div, px};

use crate::settings::SettingsWindow;

impl SettingsWindow {
    pub(super) fn top_bar(&self, cx: &mut Context<Self>) -> AnyElement {
        let bar = self.app.settings.top_bar;
        let shown = div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(Self::check(
                cx,
                "search",
                "Search button",
                bar.search,
                |s, on| {
                    s.top_bar.search = on;
                },
            ))
            .child(Self::check(
                cx,
                "app-name",
                "Focused app's name",
                bar.app_name,
                |s, on| {
                    s.top_bar.app_name = on;
                },
            ))
            .child(Self::check(cx, "date", "Date", bar.date, |s, on| {
                s.top_bar.date = on
            }))
            .child(Self::check(
                cx,
                "battery",
                "Battery",
                bar.battery,
                |s, on| {
                    s.top_bar.battery = on;
                },
            ));
        Self::rows(vec![
            self.row(
                "Position",
                Self::choose(
                    cx,
                    "position",
                    &[(BarPosition::Top, "Top"), (BarPosition::Bottom, "Bottom")],
                    bar.position,
                    |s, position| s.top_bar.position = position,
                ),
            ),
            self.row(
                "Auto-hide",
                Self::check(
                    cx,
                    "autohide",
                    "Hide until the pointer touches the edge",
                    bar.autohide,
                    |s, on| s.top_bar.autohide = on,
                ),
            ),
            self.row("Show", shown),
            self.row(
                "Clock",
                Self::choose(
                    cx,
                    "clock",
                    &[(true, "24-hour"), (false, "AM/PM")],
                    bar.clock_24h,
                    |s, on| s.top_bar.clock_24h = on,
                ),
            ),
            self.note_row(
                cx,
                "The overview button, menus, tray and warnings always show.",
            ),
        ])
    }
}
