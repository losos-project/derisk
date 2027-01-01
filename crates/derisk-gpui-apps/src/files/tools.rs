//! The tools beside the folder's name.

use derisk_files::Browser;
use derisk_words::t;
use gpui::{AnyElement, Context, IntoElement};
use mcsapi_components_gpui::Tokens;

use super::Files;
use derisk_gpui_kit::frame::Frame;

impl Files {
    /// Back, Forward, Up and Refresh, then Pin, or New folder in a picker.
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
            let icon = self.glyphs.entry(icon, cx);
            let go = cx.listener(move |this, _, _, cx| {
                this.app.go(step);
                this.sync(cx);
            });
            Frame::tool(cx, name, icon, enabled, go).into_any_element()
        };
        let mut tools = vec![
            tool(cx, t!("Back"), "go-previous", back, Browser::go_back),
            tool(cx, t!("Forward"), "go-next", forward, Browser::go_forward),
            tool(cx, t!("Up"), "go-up", true, Browser::go_up),
            tool(cx, t!("Refresh"), "view-refresh", true, Browser::refresh),
        ];
        let last = if self.picker.is_some() {
            self.new_folder(cx)
        } else {
            self.pin(browser, cx)
        };
        tools.push(last);
        tools
    }

    /// Makes a folder to pick, or to save in.
    fn new_folder(&self, cx: &mut Context<Self>) -> AnyElement {
        let icon = self.glyphs.entry("folder-new", cx);
        let ask = cx.listener(|this, _, window, cx| this.action("folder", window, cx));
        Frame::tool(cx, t!("New folder"), icon, true, ask).into_any_element()
    }

    fn pin(&self, browser: &Browser, cx: &mut Context<Self>) -> AnyElement {
        let pinned = self.app.pins.hold(browser.cwd());
        let t = Tokens::get(cx);
        let ink = if pinned { t.primary } else { t.foreground };
        let tool = Frame::tool(
            cx,
            if pinned { t!("Unpin") } else { t!("Pin") },
            self.glyphs.show("view-pin", 16.0, ink),
            pinned || self.app.pinnable().is_some(),
            cx.listener(|this, _, _, cx| {
                this.app.toggle_pin();
                this.sync(cx);
            }),
        );
        tool.into_any_element()
    }
}
