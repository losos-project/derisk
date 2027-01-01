//! The left column: the projects, and the open one's chats, routines and
//! artifacts.

use derisk_words::t;
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled as _, div, px};
use mcsapi_components_gpui::{Measure, ScrollArea, Tokens};

use super::{Agent, nav::Nav};
use derisk_agent_core::questions::AppSetup;

impl Agent {
    pub(super) fn left_column(&mut self, phone: bool, cx: &mut Context<Self>) -> AnyElement {
        let t = Tokens::get(cx);
        let mut list = ScrollArea::down("agent-left-scroll")
            .bar_outside(8.0)
            .gap(px(2.0))
            // At the bottom, near a thumb.
            .children(phone.then(|| div().flex_1()));
        list = list.child(Nav::section(
            cx,
            t!("Projects"),
            Some(cx.listener(|this, _, _, cx| this.open_setup(AppSetup::default(), None, cx))),
        ));
        list = list.children(self.project_rows(cx));
        list = list.child(Nav::section(
            cx,
            t!("Chats"),
            Some(cx.listener(|this, _, _, cx| this.new_chat(cx))),
        ));
        list = list.children(self.chat_rows(cx));
        list = list.child(Nav::section(
            cx,
            t!("Routines"),
            Some(cx.listener(|this, _, _, cx| this.new_routine(cx))),
        ));
        list = list.children(self.routine_rows(cx));
        list = list.child(Nav::section(
            cx,
            t!("Artifacts"),
            None::<fn(&_, &mut _, &mut _)>,
        ));
        list = list.children(self.artifact_rows(cx));
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(Measure::space(8.0))
            .p(Measure::space(12.0))
            .border_r_1()
            .border_color(t.border)
            .child(list)
            .into_any_element()
    }
}
