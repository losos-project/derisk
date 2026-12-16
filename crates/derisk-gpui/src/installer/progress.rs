//! The install page: the steps, how far, the recovery key and the output.

use derisk_installer::Step;
use gpui::{Context, Div, FontWeight, IntoElement, ParentElement, Styled, div, px};
use mcsapi_components_gpui::{Button, ButtonVariant, Checkbox, Progress, Tokens};

use super::InstallerView;
use crate::{
    frame::Frame,
    wizard::{busy, notice, qr, scrolling, steps},
};

impl InstallerView {
    pub(super) fn installing_page(&mut self, cx: &mut Context<Self>) -> Div {
        let t = Tokens::get(cx);
        let install = &self.state.install;
        let mut page = div().size_full().flex().flex_col().gap(px(8.0));
        if install.labels.is_empty() {
            page = page.child(busy("Starting…"));
        } else if !install.showing_key() {
            page = page.child(steps(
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
            page = page.child(Progress::new(fraction));
        }
        if let Some(message) = &install.error {
            page = page.child(notice(&t, message.clone(), true));
        }
        if install.done && !install.failed {
            page = page.child(
                div()
                    .font_weight(FontWeight::BOLD)
                    .child("Installed. Remove the installer's medium, then restart."),
            );
        }
        if install.recovery.is_some() {
            page = page.child(self.recovery_key(cx));
        }
        page = page.child(self.details_toggle(cx));
        if self.state.install.show_log || self.state.install.failed {
            page = page.child(self.log(cx));
        }
        debug_assert_eq!(self.state.step, Step::Installing);
        page
    }

    /// The key, its QR code, the notice and the box under them, scrolling on
    /// a screen too short for all four so the box is never out of reach and
    /// Restart never stuck.
    fn recovery_key(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = Tokens::get(cx);
        let (mono, _) = Frame::monospace(cx);
        let Some((key, code)) = &self.state.install.recovery else {
            return div();
        };
        let mut body = div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(
                div()
                    .text_size(px(13.0))
                    .font_weight(FontWeight::BOLD)
                    .child("Recovery key"),
            )
            .child(
                div()
                    .font_family(mono)
                    .text_size(px(16.0))
                    .child(key.clone()),
            );
        if let Some(code) = code {
            body = body.child(qr(code, 168.0));
        }
        let kept = self.state.install.recovery_kept;
        body = body
            .child(notice(
                &t,
                "Write this down or scan it, and keep it apart from the computer. It unlocks the system's data without the PIN, and it is not shown again.",
                false,
            ))
            .child(
                Checkbox::new("recovery-kept", kept)
                    .label("I have kept the recovery key")
                    .on_change(cx.listener(|this, on: &bool, _, cx| {
                        this.state.install.recovery_kept = *on;
                        cx.notify();
                    })),
            );
        div()
            .flex_1()
            .min_h(px(120.0))
            .child(scrolling("recovery-key", body))
    }

    fn details_toggle(&self, cx: &mut Context<Self>) -> Div {
        let label = if self.state.install.show_log {
            "Hide details"
        } else {
            "Show details"
        };
        div().child(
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
