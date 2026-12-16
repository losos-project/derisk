//! The page shown, its buttons, and Enter.

use derisk_installer::{Nav, Step};
use gpui::{Context, Div, IntoElement, ParentElement, Render, Styled, Subscription, Window, div};

use super::InstallerView;
use crate::wizard::{Card, Forward, ReportPage};

impl InstallerView {
    /// Enter moves on, as in any dialog, unless the page is the one that
    /// erases a disk, or a note whose field wants the Enter. The field binds
    /// Enter itself, which gpui dispatches instead of key listeners, so the
    /// keystroke is caught before bindings are matched.
    pub(super) fn watch_keys(&mut self, cx: &mut Context<Self>) {
        let this = cx.entity().downgrade();
        self.keys = Some(cx.intercept_keystrokes(move |event, _, cx| {
            if event.keystroke.key != "enter" || event.keystroke.modifiers.modified() {
                return;
            }
            let moved = this
                .update(cx, |this, cx| {
                    this.sync(cx);
                    let heading = this.state.heading();
                    let plain = heading.next.enabled
                        && !heading.next.destructive
                        && this.state.step != Step::Report;
                    if plain {
                        this.press(Nav::Next, cx);
                    }
                    plain
                })
                .unwrap_or(false);
            if moved {
                cx.stop_propagation();
            }
        }) as Subscription);
    }

    fn body(&mut self, cx: &mut Context<Self>) -> Div {
        match self.state.step {
            Step::Welcome => self.welcome(cx),
            Step::Network => div().size_full().child(self.network.clone()),
            Step::Disk => self.disk_page(cx),
            Step::Pin => self.pin_page(cx),
            Step::Confirm => self.confirm_page(cx),
            Step::Installing => self.installing_page(cx),
            Step::Report => ReportPage::element(&self.state.report, &self.note, cx),
        }
    }
}

impl Render for InstallerView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.sync(cx);
        let heading = self.state.heading();
        let body = self.body(cx);
        let mut card = Card::new(heading.title, heading.subtitle)
            .dots(self.state.step.index(), Step::PAGES.len());
        if heading.back {
            card = card.back(cx.listener(|this, _, _, cx| this.press(Nav::Back, cx)));
        }
        card.forward(
            Forward::new(
                heading.next.label,
                heading.next.enabled,
                cx.listener(|this, _, _, cx| this.press(Nav::Next, cx)),
            )
            .destructive(heading.next.destructive),
        )
        .element(body, window, cx)
    }
}
