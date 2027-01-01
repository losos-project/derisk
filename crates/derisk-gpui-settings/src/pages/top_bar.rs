//! The Top bar page.

use derisk_settings_model::{BarPosition, Notch};
use derisk_words::t;
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div};
use mcsapi_components_gpui::Measure;

use crate::{SettingsWindow, dial::Dial};

impl SettingsWindow {
    pub(super) fn top_bar(&self, cx: &mut Context<Self>) -> AnyElement {
        let bar = self.app.settings.top_bar;
        let shown = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(Measure::space(8.0))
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
                    t!("Until you reach the edge"),
                    bar.autohide,
                    |s, on| s.top_bar.autohide = on,
                ),
            ),
            self.row(t!("Notch"), self.notch(cx)),
            self.opacity(
                cx,
                t!("Opacity"),
                self.app.settings.appearance.panels.top_bar,
                |s, v| s.appearance.panels.top_bar = Dial::whole(v),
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
        ])
    }

    /// Whether the system finds the notch's width, or the width.
    fn notch(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        div()
            .w_full()
            .flex()
            .flex_col()
            .items_end()
            .gap(Measure::space(8.0))
            .child(Self::check(
                cx,
                "notch-automatic",
                t!("Automatic"),
                self.app.settings.top_bar.notch() == Notch::Automatic,
                |s, on| {
                    s.top_bar.set_notch(if on {
                        Notch::Automatic
                    } else {
                        s.top_bar.notch().by_hand()
                    });
                },
            ))
            .children(self.notch_width(cx))
    }

    /// The slider of a notch set by hand.
    fn notch_width(&self, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        let Notch::Width(width) = self.app.settings.top_bar.notch() else {
            return None;
        };
        let dial = Dial::new("notch", width.into(), 0.0, 400.0)
            .suffix(" px")
            .zero(t!("None"));
        Some(self.dial(cx, dial, |s, v| {
            s.top_bar.set_notch(Notch::Width(Dial::whole(v)));
        }))
    }
}
