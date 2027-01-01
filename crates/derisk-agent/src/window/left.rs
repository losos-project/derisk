//! The left column: new chat, then the open project's chats, routines and
//! artifacts, over the list of projects.

use derisk_words::t;
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled as _, div, px};
use mcsapi_components_gpui::{Button, ScrollArea, Tokens};

use super::{Agent, nav::Nav};
use derisk_agent_core::questions::AppSetup;

impl Agent {
    pub(super) fn left_column(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let t = Tokens::get(cx);
        let mut list = ScrollArea::down("agent-left-scroll")
            .bar_outside(8.0)
            .gap(px(2.0));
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
            .gap(px(8.0))
            .p(px(12.0))
            .border_r_1()
            .border_color(t.border)
            .child(Nav::title(cx, t!("Agent")))
            .child(
                div().w_full().child(
                    Button::new(t!("New chat"))
                        .on_click(cx.listener(|this, _, _, cx| this.new_chat(cx))),
                ),
            )
            .child(list)
            .into_any_element()
    }
}
