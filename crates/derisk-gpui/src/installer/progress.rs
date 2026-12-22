//! The install page: the steps, how far, the recovery key and the output.

use derisk_installer::Step;
use gpui::{
    AnyElement, Context, Div, FontWeight, InteractiveElement as _, IntoElement, ParentElement,
    StatefulInteractiveElement as _, Styled, div, px,
};
use mcsapi_components_gpui::{Button, ButtonVariant, Checkbox, Progress, Tokens};

use super::InstallerView;
use crate::{
    frame::Frame,
    wizard::{Stack, alarm, busy, notice, qr, scrolling, steps},
};

impl InstallerView {
    pub(super) fn installing_page(&mut self, cx: &mut Context<Self>) -> Div {
        let t = Tokens::get(cx);
        let install = &self.state.install;
        let mut page = Stack::new();
        if install.labels.is_empty() {
            page = page.item(busy("Starting…"));
        } else if !install.showing_key() {
            page = page.item(steps(
                &t,
                install.labels.iter().map(String::as_str),
                install.current,
                install.failed,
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
                .item(div().child("Installed. Remove the installer's medium, then restart."))
                .space(8.0);
        }
        let mut column = div().size_full().flex().flex_col().gap(px(3.0));
        column = column.child(page.into_div());
        if install.recovery.is_some() {
            column = column.child(self.recovery_key(cx));
        }
        let failed = self.state.install.failed;
        if !failed {
            column = column.child(self.details_toggle(cx));
        }
        if self.state.install.show_log || failed {
            column = column.child(self.log(cx));
        }
        debug_assert_eq!(self.state.step, Step::Installing);
        column
    }

    /// The key, its QR code, the notice and the box under them, scrolling on
    /// a screen too short for all four so the box is never out of reach and
    /// Restart never stuck.
    fn recovery_key(&self, cx: &mut Context<Self>) -> AnyElement {
        let t = Tokens::get(cx);
        let (mono, _) = Frame::monospace(cx);
        let Some((key, code)) = &self.state.install.recovery else {
            return div().into_any_element();
        };
        let mut body = Stack::new()
            .item(
                div()
                    .text_size(px(12.0))
                    .font_weight(FontWeight::MEDIUM)
                    .child("Recovery key"),
            )
            .item(Self::key_lines(key, mono, t.foreground))
            .space(5.0);
        if let Some(code) = code {
            body = body.item(qr(code, 200.0)).space(7.0);
        }
        let kept = self.state.install.recovery_kept;
        body = body
            .item(notice(
                &t,
                "Write this down or scan it, and keep it apart from the computer. It unlocks the system's data without the PIN, and it is not shown again."))
            .item(
                div().flex().child(
                    Checkbox::new("recovery-kept", kept)
                        .label("I have kept the recovery key")
                        .on_change(cx.listener(|this, on: &bool, _, cx| {
                            this.state.install.recovery_kept = *on;
                            cx.notify();
                        })),
                ),
            )
            .space(8.0);
        div()
            .id("recovery-key")
            .flex_shrink(1.0)
            .min_h(px(120.0))
            .overflow_y_scroll()
            .child(body.into_div())
            .into_any_element()
    }

    /// The key wrapped after a hyphen, which GPUI does not do.
    fn key_lines(key: &str, mono: gpui::SharedString, color: gpui::Hsla) -> Div {
        let mut lines = div()
            .flex()
            .flex_wrap()
            .font_family(mono)
            .text_size(px(16.0))
            .text_color(color);
        for part in key.split_inclusive('-') {
            lines = lines.child(part.to_owned());
        }
        lines
    }

    fn details_toggle(&self, cx: &mut Context<Self>) -> Div {
        let label = if self.state.install.show_log {
            "Hide details"
        } else {
            "Show details"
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

    /// Shown by itself after a failure: it is what says why.
    fn log(&self, cx: &mut Context<Self>) -> Div {
        let t = Tokens::get(cx);
        let (mono, _) = Frame::monospace(cx);
        let mut lines = div().flex().flex_col();
        for line in &self.state.install.log {
            lines = lines.child(div().child(line.clone()));
        }
        div().flex_1().min_h(px(80.0)).child(
            scrolling("install-log", lines)
                .font_family(mono)
                .text_size(px(12.0))
                .text_color(t.muted_foreground),
        )
    }
}
