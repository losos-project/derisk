//! What the pages that are not a grid of rows are made of: a heading, a
//! line of explanation, an error, and work in progress.

use std::time::{Duration, Instant};

use derisk_settings::stuck;
use gpui::{AnyElement, Context, Div, FontWeight, IntoElement, ParentElement, Styled, div, px};
use mcsapi_components_gpui::{Button, ButtonSize, ButtonVariant, Spinner, Tokens};

use super::SettingsWindow;
use crate::frame::Frame;

/// The one piece of work a page shows as running, and how long it has.
#[derive(Default)]
pub(super) struct Work {
    label: String,
    since: Option<Instant>,
    /// Whether the session sends reports, once asked.
    can_report: Option<bool>,
    reported: bool,
}

impl SettingsWindow {
    /// A section's heading.
    pub(super) fn heading(text: impl Into<gpui::SharedString>) -> Div {
        div().font_weight(FontWeight::SEMIBOLD).child(text.into())
    }

    /// A section: its `parts` one under the other.
    pub(super) fn section(parts: Vec<AnyElement>) -> Div {
        div().flex().flex_col().gap(px(8.0)).children(parts)
    }

    /// An error in the colour the theme gives failures.
    pub(super) fn failure(cx: &gpui::App, text: impl Into<gpui::SharedString>) -> Div {
        div()
            .text_color(Tokens::get(cx).destructive)
            .child(text.into())
    }

    /// A spinner with `label`, for work in progress. Once the same work has
    /// run for [`stuck::AFTER`] it says so and, where the session sends
    /// reports, offers one.
    pub(super) fn working(&mut self, label: &str, cx: &mut Context<Self>) -> Div {
        if self.work.label != label || self.work.since.is_none() {
            self.work = Work {
                label: label.to_owned(),
                since: Some(Instant::now()),
                ..Work::default()
            };
        }
        let seconds = self
            .work
            .since
            .map_or(Duration::ZERO, |since| since.elapsed());
        let mut line = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.0))
            .child(Spinner::new())
            .child(label.to_owned());
        if seconds < stuck::AFTER {
            return line;
        }
        if self.work.can_report.is_none() {
            // Asked once, off the window's thread: it is a socket call.
            self.work.can_report = Some(false);
            cx.spawn(async move |this, cx| {
                let can = cx
                    .background_executor()
                    .spawn(async { stuck::can_report() })
                    .await;
                this.update(cx, |this, cx| {
                    this.work.can_report = Some(can);
                    cx.notify();
                })
                .ok();
            })
            .detach();
        }
        line = line.child(Frame::note(
            cx,
            "This is taking much longer than it should.",
        ));
        if self.work.can_report == Some(true) {
            line = line.child(if self.work.reported {
                Frame::note(cx, "Reported.").into_any_element()
            } else {
                let label = label.to_owned();
                Button::new("Report it")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.work.reported = true;
                        stuck::report(&label, seconds.as_secs());
                        cx.notify();
                    }))
                    .into_any_element()
            });
        }
        line
    }

    /// Forgets the work shown, for a page that has none now.
    pub(super) fn idle(&mut self) {
        self.work = Work::default();
    }
}
