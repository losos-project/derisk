//! The Top bar page.

use derisk_settings_model::BarPosition;
use derisk_words::t;
use gpui::{AnyElement, Context, ParentElement, Styled, div, px};

use crate::SettingsWindow;

impl SettingsWindow {
    pub(super) fn top_bar(&self, cx: &mut Context<Self>) -> AnyElement {
        let bar = self.app.settings.top_bar;
        let shown = div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(Self::line(Self::check(
                cx,
                "search",
                t!("Search button"),
                bar.shows.search,
                |s, on| {
                    s.top_bar.shows.search = on;
                },
            )))
            .child(Self::line(Self::check(
                cx,
                "app-name",
                t!("Focused app's name"),
                bar.shows.app_name,
                |s, on| {
                    s.top_bar.shows.app_name = on;
                },
            )))
            .child(Self::line(Self::check(
                cx,
                "date",
                t!("Date"),
                bar.clock.date,
                |s, on| {
                    s.top_bar.clock.date = on;
                },
            )))
            .child(Self::line(Self::check(
                cx,
                "battery",
                t!("Battery"),
                bar.shows.battery,
                |s, on| {
                    s.top_bar.shows.battery = on;
                },
            )));
        Self::rows(vec![
            self.row(
                t!("Position"),
                Self::choose(
                    cx,
                    "position",
                    &[
                        (BarPosition::Top, t!("Top")),
                        (BarPosition::Bottom, t!("Bottom")),
                    ],
                    bar.position,
                    |s, position| s.top_bar.position = position,
                ),
            ),
            self.row(
                t!("Auto-hide"),
                Self::check(
                    cx,
                    "autohide",
                    t!("Hide until the pointer touches the edge"),
                    bar.autohide,
                    |s, on| s.top_bar.autohide = on,
                ),
            ),
            self.row(t!("Show"), shown),
            self.row(
                t!("Clock"),
                Self::choose(
                    cx,
                    "clock",
                    &[(true, "24-hour"), (false, "AM/PM")],
                    bar.clock.hours_24,
                    |s, on| s.top_bar.clock.hours_24 = on,
                ),
            ),
            self.note_row(
                cx,
                t!("The overview button, menus, tray and warnings always show."),
            ),
        ])
    }
}
