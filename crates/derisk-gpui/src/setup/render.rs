//! The page shown, its buttons, and Enter.

use derisk_setup::{Nav, Step};
use gpui::{Context, Div, IntoElement, ParentElement, Render, Styled, Subscription, Window, div};

use super::SetupView;
use crate::wizard::{Card, Forward};

impl SetupView {
    /// Enter moves on, as in any dialog, when the page can. The fields
    /// bind Enter themselves, which gpui dispatches instead of key
    /// listeners, so the keystroke is caught before bindings are matched.
    pub(super) fn watch_keys(&mut self, cx: &mut Context<Self>) {
        let this = cx.entity().downgrade();
        self.subscriptions
            .push(cx.intercept_keystrokes(move |event, _, cx| {
                if event.keystroke.key != "enter" || event.keystroke.modifiers.modified() {
                    return;
                }
                let moved = this
                    .update(cx, |this, cx| {
                        this.account.sync(&mut this.state, cx);
                        let buttons = this.state.buttons();
                        // Not "Set up": that starts writing an account.
                        let plain = buttons.enabled && this.state.step != Step::Account;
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
            Step::Language => self.language_page(cx),
            Step::Keyboard => self.keyboard_page(cx),
            Step::TimeZone => self.zone_page(cx),
            Step::Network => div().size_full().child(self.network.clone()),
            Step::Account => self.account.page(&self.state, cx),
            Step::Applying => self.applying_page(cx),
        }
    }
}

impl Render for SetupView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.account.sync(&mut self.state, cx);
        let step = self.state.step;
        let buttons = self.state.buttons();
        let body = self.body(cx);
        let mut card = Card::new(step.title(), step.subtitle()).dots(
            (step != Step::Applying).then(|| step.index()),
            Step::PAGES.len(),
        );
        if buttons.back {
            card = card.back(cx.listener(|this, _, _, cx| this.press(Nav::Back, cx)));
        }
        card.forward(Forward::new(
            buttons.label,
            buttons.enabled,
            cx.listener(|this, _, _, cx| this.press(Nav::Next, cx)),
        ))
        .element(body, window, cx)
    }
}
