//! The left column: new chat, then the open project's chats, routines and
//! artifacts, over the list of projects.

use gpui::{
    AnyElement, Context, InteractiveElement as _, IntoElement, ParentElement,
    StatefulInteractiveElement as _, Styled as _, div, px,
};
use mcsapi_components_gpui::{Button, Tokens};

use super::{Agent, Page, nav::Nav};
use crate::questions::AppSetup;

impl Agent {
    pub(super) fn left_column(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let t = Tokens::get(cx);
        let mut list = div()
            .id("agent-left-scroll")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(px(2.0));
        list = list.child(Nav::section(
            cx,
            "Projects",
            Some(cx.listener(|this, _, _, cx| this.open_setup(AppSetup::default(), None, cx))),
        ));
        list = list.children(self.project_rows(cx));
        list = list.child(Nav::section(
            cx,
            "Chats",
            Some(cx.listener(|this, _, _, cx| {
                this.page = Page::NewChat;
                this.pane = super::Pane::Center;
                cx.notify();
            })),
        ));
        list = list.children(self.chat_rows(cx));
        list = list.child(Nav::section(
            cx,
            "Routines",
            Some(cx.listener(|this, _, _, cx| this.new_routine(cx))),
        ));
        list = list.children(self.routine_rows(cx));
        list = list.child(Nav::section(
            cx,
            "Artifacts",
            None::<fn(&_, &mut _, &mut _)>,
        ));
        list = list.children(self.artifact_rows(cx));
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .p(px(12.0))
            .bg(t.card)
            .child(Nav::title(cx, "Agent"))
            .child(
                div()
                    .w_full()
                    .child(
                        Button::new("New chat").on_click(cx.listener(|this, _, _, cx| {
                            this.page = Page::NewChat;
                            this.pane = super::Pane::Center;
                            cx.notify();
                        })),
                    ),
            )
            .child(list)
            .into_any_element()
    }
}
