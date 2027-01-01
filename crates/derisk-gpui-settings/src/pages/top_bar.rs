//! The Top bar page.

use derisk_settings_model::BarPosition;
use gpui::{AnyElement, Context, ParentElement, Styled, div, px};

use crate::{SettingsWindow, dial::Dial};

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
                bar.shows.search,
                |s, on| {
                    s.top_bar.shows.search = on;
                },
            ))
            .child(Self::check(
                cx,
                "app-name",
                "Focused app's name",
                bar.shows.app_name,
                |s, on| {
                    s.top_bar.shows.app_name = on;
                },
            ))
            .child(Self::check(cx, "date", "Date", bar.clock.date, |s, on| {
                s.top_bar.clock.date = on;
            }))
            .child(Self::check(
                cx,
                "battery",
                "Battery",
                bar.shows.battery,
                |s, on| {
                    s.top_bar.shows.battery = on;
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
            self.row(
                "Notch",
                self.dial(
                    cx,
                    Dial::new("notch", bar.notch.into(), 0.0, 400.0)
                        .suffix(" px")
                        .zero("None"),
                    |s, v| s.top_bar.notch = Dial::whole(v),
                ),
            ),
            self.row("Show", shown),
            self.row(
                "Clock",
                Self::choose(
                    cx,
                    "clock",
                    &[(true, "24-hour"), (false, "AM/PM")],
                    bar.clock.hours_24,
                    |s, on| s.top_bar.clock.hours_24 = on,
                ),
            ),
            self.note_row(cx, "The overview button, tray and warnings always show."),
        ])
    }
}
