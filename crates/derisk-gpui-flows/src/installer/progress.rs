//! The install page: the steps, how far, the recovery key and the output.

use derisk_installer::Step;
use derisk_words::t;
use gpui::{AnyElement, Context, Div, FontWeight, IntoElement, ParentElement, Styled, div};
use mcsapi_components_gpui::{
    Button, ButtonVariant, Measure, Progress, ScrollArea, Switch, Tokens,
};

use super::InstallerView;
use derisk_gpui_kit::frame::Frame;
use derisk_gpui_wizard::{Current, Stack, alarm, busy, filled, notice, qr, steps};

impl InstallerView {
    pub(super) fn installing_page(&mut self, cx: &mut Context<Self>) -> Div {
        let t = Tokens::get(cx);
        let install = &self.state.install;
        let mut page = Stack::new();
        if install.refused() {
            // It never started, so there are no steps to show.
        } else if install.labels.is_empty() {
            page = page.item(busy(t!("Starting…")));
        } else if !install.showing_key() {
            page = page.item(steps(
                &t,
                install.labels.iter().map(String::as_str),
                install.current,
                Current::minutes(install.failed),
            ));
        }
        if let Some(fraction) = install.fraction
            && !install.done
            && !install.failed
        {
            page = page.item(Progress::new(fraction)).space(8.0);
        }
        if let Some(message) = &install.error {
            page = page.item(alarm(&t, message.clone()));
        }
        if install.done && !install.failed {
            page = page
                .item(div().child(t!(
                    "Installed. Remove the installer's medium, then restart."
                )))
                .space(8.0);
        }
        let mut column = ScrollArea::down("installing")
            .gap(Measure::space(3.0))
            .child(page.into_div());
        if install.recovery.is_some() {
            column = column.child(self.recovery_key(cx));
        }
        let failed = self.state.install.failed;
        if !failed {
            column = column.child(self.details_toggle(cx));
        }
        if self.state.install.show_log || failed {
            // It is what says why, so a failure shows it unasked.
            column = column.child(self.log.view(&self.state.install.log, cx));
        }
        debug_assert_eq!(self.state.step, Step::Installing);
        filled(column)
    }

    /// The key, its QR code, the notice and the box under them, scrolling on
    /// a screen too short for all four so the box is never out of reach and
    /// Restart never stuck.
    fn recovery_key(&self, cx: &mut Context<Self>) -> AnyElement {
        let t = Tokens::get(cx);
        let (mono, _) = Frame::monospace(cx);
        let Some(key) = &self.state.install.recovery else {
            return div().into_any_element();
        };
        let mut body = Stack::new()
            .item(
                div()
                    .text_size(Measure::text(12.0))
                    .font_weight(FontWeight::MEDIUM)
                    .child(t!("Recovery key")),
            )
            .item(Self::key_lines(&key.text, mono, t.foreground))
            .space(5.0);
        if let Some(code) = &key.code {
            body = body.item(qr(code, 150.0)).space(7.0);
        }
        body = body
            .item(notice(
                &t,
                t!("Write this down or scan it, and keep it apart from the computer. It unlocks the system's data without the PIN, and it is not shown again.")))
            .item(
                div().flex().child(
                    Switch::new("recovery-kept", key.kept)
                        .label(t!("I have kept the recovery key"))
                        .on_change(cx.listener(|this, on: &bool, _, cx| {
                            if let Some(key) = &mut this.state.install.recovery {
                                key.kept = *on;
                            }
                            cx.notify();
                        })),
                ),
            )
            .space(8.0);
        div()
            .flex_initial()
            .min_h(Measure::control(120.0))
            .flex()
            .flex_col()
            .child(
                ScrollArea::down("recovery-key")
                    .hug()
                    .child(body.into_div()),
            )
            .into_any_element()
    }

    /// The key wrapped after a hyphen, which GPUI does not do.
    fn key_lines(key: &str, mono: gpui::SharedString, color: gpui::Hsla) -> Div {
        let mut lines = div()
            .flex()
            .flex_wrap()
            .font_family(mono)
            .text_size(Measure::text(16.0))
            .text_color(color);
        for part in key.split_inclusive('-') {
            lines = lines.child(part.to_owned());
        }
        lines
    }

    fn details_toggle(&self, cx: &mut Context<Self>) -> Div {
        let label = if self.state.install.show_log {
            t!("Hide details")
        } else {
            t!("Show details")
        };
        div().flex().child(
            Button::new(label)
                .id("install-details")
                .variant(ButtonVariant::Ghost)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.state.install.show_log = !this.state.install.show_log;
                    cx.notify();
                })),
        )
    }
}
