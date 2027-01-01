//! What the pages that are not a grid of rows are made of: a heading, a
//! line of explanation, an error, and work in progress.

use derisk_words::t;
use std::time::{Duration, Instant};

use derisk_settings::stuck;
use gpui::{AnyElement, Context, Div, FontWeight, IntoElement, ParentElement, Styled, div};
use mcsapi_components_gpui::{Button, ButtonSize, ButtonVariant, Measure, Spinner, Tokens};

use super::SettingsWindow;
use derisk_gpui_kit::frame::Frame;

/// The one piece of work a page shows as running, and how long it has.
#[derive(Default)]
pub(super) struct Work {
    label: String,
    since: Option<Instant>,
    /// Whether the session sends reports, once asked.
    can_report: Option<bool>,
    reported: bool,
}

impl Work {
    /// How long `label` has been running at `now`; another label is other
    /// work, which starts from nothing.
    fn running(&mut self, label: &str, now: Instant) -> Duration {
        if self.label != label || self.since.is_none() {
            *self = Self {
                label: label.to_owned(),
                since: Some(now),
                ..Self::default()
            };
        }
        self.since
            .map_or(Duration::ZERO, |since| now.duration_since(since))
    }
}

impl SettingsWindow {
    /// A section's heading.
    pub(super) fn heading(text: impl Into<gpui::SharedString>) -> Div {
        div().font_weight(FontWeight::SEMIBOLD).child(text.into())
    }

    /// The refresh icon beside the heading of a list, which looks for what is
    /// in the list `again`.
    pub(super) fn refresh(
        &self,
        cx: &Context<Self>,
        free: bool,
        again: fn(&mut Self),
    ) -> AnyElement {
        let icon = self.glyphs.entry("view-refresh", cx);
        let press = cx.listener(move |this, _, _, cx| {
            again(this);
            cx.notify();
        });
        Frame::tool(cx, t!("Refresh"), icon, free, press).into_any_element()
    }

    /// A section: its `parts` one under the other.
    pub(super) fn section(parts: Vec<AnyElement>) -> Div {
        div()
            .flex()
            .flex_col()
            .gap(Measure::space(8.0))
            .children(parts)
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
        let seconds = self.work.running(label, Instant::now());
        let mut line = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(Measure::space(8.0))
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
            t!("This is taking much longer than it should."),
        ));
        if self.work.can_report == Some(true) {
            line = line.child(if self.work.reported {
                Frame::note(cx, t!("Reported.")).into_any_element()
            } else {
                let label = label.to_owned();
                Button::new(t!("Report it"))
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

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::{Work, stuck};

    #[test]
    fn work_is_late_only_after_running_that_long_without_a_break() {
        let start = Instant::now();
        let mut work = Work::default();
        assert_eq!(work.running("Pairing…", start), Duration::ZERO);
        let late = start + stuck::AFTER;
        assert_eq!(work.running("Pairing…", late), stuck::AFTER);
        // Other work is timed apart, and so is the next one of the name.
        assert_eq!(work.running("Connecting…", late), Duration::ZERO);
        work = Work::default();
        assert_eq!(work.running("Pairing…", late), Duration::ZERO);
    }
}
