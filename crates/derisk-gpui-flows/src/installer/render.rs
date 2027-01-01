//! The page shown, its buttons, and Enter.

use derisk_installer::{Nav, Step};
use derisk_words::t;
use gpui::{Context, Div, IntoElement, ParentElement, Render, Styled, Subscription, Window, div};
use mcsapi_components_gpui::Tokens;

use super::{InstallerView, story::Story};
use derisk_gpui_wizard::{Forward, Page, ReportPage, filled};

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
            Step::Report => {
                let page = ReportPage {
                    strong: Tokens::get(cx).foreground,
                    filled: true,
                };
                filled(page.element(&self.state.report, &self.note, cx))
            }
        }
    }

    /// Whether the page's body wants all the room there is.
    fn fills(&self) -> bool {
        let install = &self.state.install;
        match self.state.step {
            Step::Report => true,
            Step::Installing => install.show_log || install.failed || install.showing_key(),
            _ => false,
        }
    }
}

impl Render for InstallerView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.sync(cx);
        let at = Story(&self.state).at();
        self.stage.turn(at, self.state.install.failed, window, cx);
        let heading = self.state.heading();
        let body = self.body(cx);
        let worked = self.stage.told().worked();
        let first = self.state.step == Step::Welcome;
        let title = if first {
            t!("Install %{name}", name = self.state.name)
        } else {
            heading.title.to_owned()
        };
        let subtitle = if first {
            t!("It goes onto the disk you choose and replaces everything on it.")
        } else {
            heading.subtitle
        };
        let mut page = Page::new(title, subtitle)
            .hero(first)
            .fills(self.fills())
            .sentence(Story(&self.state).sentence(worked));
        if heading.back {
            page = page.back(cx.listener(|this, _, _, cx| this.press(Nav::Back, cx)));
        }
        page.forward(
            Forward::new(
                heading.next.label,
                heading.next.enabled,
                cx.listener(|this, _, _, cx| this.press(Nav::Next, cx)),
            )
            .destructive(heading.next.destructive),
        )
        .element(body, &mut self.stage, window, cx)
    }
}
