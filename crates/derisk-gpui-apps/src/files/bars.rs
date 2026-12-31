//! The pieces around the listing: the back and forward tools and the action
//! bar.

use derisk_files::{Browser, ClipboardOp};
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div, px};
use mcsapi_components_gpui::{Button, ButtonVariant, Tokens};

use super::Files;
use derisk_gpui_kit::frame::Frame;

impl Files {
    /// The tools beside the folder's name.
    pub(super) fn moves(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(browser) = &self.app.browser else {
            return Vec::new();
        };
        let (back, forward) = (browser.can_go_back(), browser.can_go_forward());
        let tool = |cx: &mut Context<Self>,
                    name: &'static str,
                    icon: &str,
                    enabled: bool,
                    step: fn(&mut Browser) -> std::io::Result<()>| {
            let icon = self.symbol(icon, cx);
            let go = cx.listener(move |this, _, _, cx| {
                this.app.go(step);
                this.sync(cx);
            });
            Frame::tool(cx, name, icon, enabled, go).into_any_element()
        };
        let pinned = self.app.pins.hold(browser.cwd());
        let t = Tokens::get(cx);
        let ink = if pinned { t.primary } else { t.foreground };
        let pin = Frame::tool(
            cx,
            if pinned { "Unpin" } else { "Pin" },
            self.glyphs.show("view-pin", 16.0, ink),
            pinned || self.app.pinnable().is_some(),
            cx.listener(|this, _, _, cx| {
                this.app.toggle_pin();
                this.sync(cx);
            }),
        );
        vec![
            tool(cx, "Back", "go-previous", back, Browser::go_back),
            tool(cx, "Forward", "go-next", forward, Browser::go_forward),
            tool(cx, "Up", "go-up", true, Browser::go_up),
            tool(cx, "Refresh", "view-refresh", true, Browser::refresh),
            pin.into_any_element(),
        ]
    }

    pub(super) fn action_bar(&self, phone: bool, cx: &mut Context<Self>) -> AnyElement {
        let t = Tokens::get(cx);
        let (selected, can_trash, clipboard) =
            self.app.browser.as_ref().map_or((0, false, false), |b| {
                (
                    b.selection().len(),
                    b.trash().is_some(),
                    b.clipboard().is_some(),
                )
            });
        let status = self
            .app
            .status
            .as_ref()
            .filter(|_| self.app.error.is_none())
            .map(|status| {
                div()
                    .text_color(t.primary)
                    .child(status.clone())
                    .into_any_element()
            });
        let outline = |label: &'static str| Button::new(label).variant(ButtonVariant::Outline);
        let buttons = vec![
            Button::new("New folder")
                .on_click(cx.listener(|this, _, window, cx| this.action("folder", window, cx)))
                .into_any_element(),
            outline("New file")
                .on_click(cx.listener(|this, _, window, cx| this.action("file", window, cx)))
                .into_any_element(),
            outline("Open with")
                .enabled(self.app.chosen_file().is_some())
                .on_click(cx.listener(|this, _, _, cx| this.ask_for_app(cx)))
                .into_any_element(),
            outline("Rename")
                .enabled(selected == 1)
                .on_click(cx.listener(|this, _, window, cx| this.action("rename", window, cx)))
                .into_any_element(),
            outline("Copy")
                .enabled(selected > 0)
                .on_click(cx.listener(|this, _, _, cx| {
                    if let Some(browser) = &mut this.app.browser {
                        browser.set_clipboard(ClipboardOp::Copy);
                    }
                    cx.notify();
                }))
                .into_any_element(),
            outline("Cut")
                .enabled(selected > 0)
                .on_click(cx.listener(|this, _, _, cx| {
                    if let Some(browser) = &mut this.app.browser {
                        browser.set_clipboard(ClipboardOp::Cut);
                    }
                    cx.notify();
                }))
                .into_any_element(),
            outline("Paste")
                .enabled(clipboard)
                .on_click(cx.listener(|this, _, window, cx| this.action("paste", window, cx)))
                .into_any_element(),
            Button::new("Move to trash")
                .variant(ButtonVariant::Destructive)
                .enabled(selected > 0 && can_trash)
                .on_click(cx.listener(|this, _, window, cx| this.action("trash", window, cx)))
                .into_any_element(),
        ];
        if phone {
            // A phone has no room for the line beside the buttons.
            let bar = Frame::action_bar(cx, status.into_iter().collect(), Vec::new());
            return div()
                .flex_none()
                .child(bar)
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(8.0))
                        .px(px(12.0))
                        .py(px(8.0))
                        .children(buttons),
                )
                .into_any_element();
        }
        Frame::action_bar(cx, status.into_iter().collect(), buttons).into_any_element()
    }
}
