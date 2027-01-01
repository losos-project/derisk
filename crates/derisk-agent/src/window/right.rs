//! The right side: the app that runs, the project's pull requests and its
//! MCP servers, under tabs.

use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled as _, div};
use mcsapi_components_gpui::{Measure, Tabs, Tokens};

use super::{Agent, RightTab};

impl Agent {
    pub(super) fn right_side(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let t = Tokens::get(cx);
        let selected = RightTab::ALL
            .iter()
            .position(|tab| *tab == self.right_tab)
            .unwrap_or(0);
        let tabs = Tabs::new(
            "right-tabs",
            RightTab::ALL.iter().map(|tab| tab.title()),
            selected,
        )
        .on_change(cx.listener(|this, index: &usize, _, cx| {
            if let Some(tab) = RightTab::ALL.get(*index) {
                this.right_tab = *tab;
            }
            cx.notify();
        }));
        let body = match self.right_tab {
            RightTab::Preview => self.preview_tab(cx),
            RightTab::PullRequests => self.pulls_tab(cx),
            RightTab::Mcp => self.mcp_tab(cx),
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(Measure::space(8.0))
            .p(Measure::space(12.0))
            .border_l_1()
            .border_color(t.border)
            .child(div().child(tabs))
            .child(div().flex_1().min_h_0().child(body))
            .into_any_element()
    }
}
