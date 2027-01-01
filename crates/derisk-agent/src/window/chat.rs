//! The pages for talking to the agent: a new chat, and a chat so far.

use derisk_gpui_kit::frame::Frame;
use derisk_words::{Words, mark, t};
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled as _, div, px};
use mcsapi_components_gpui::{
    Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, Measure, ScrollArea, Spinner,
};

use super::{Agent, Page, fields::Field, nav::Nav, transcript::Row};
use derisk_agent_core::questions::AppSetup;

/// What a new chat suggests asking.
const IDEAS: [&str; 4] = [
    mark!("Build a todo app with filters in the preview"),
    mark!("Write a pm build file for ripgrep and explain it"),
    mark!("Snap my terminal left and this window right"),
    mark!("Review the open pull requests"),
];

impl Agent {
    pub(super) fn new_chat_page(&self, cx: &mut Context<Self>) -> AnyElement {
        let hint = match self.project() {
            Some(project) if project.folders.is_empty() => t!(
                "%{name} has no folders yet; the agent will work in the Agent's data folder.",
                name = project.name
            ),
            Some(project) => t!(
                "Working in %{folders}",
                folders = project.folders[0].display()
            ),
            None => t!("Set up a project to start.").to_owned(),
        };
        let ideas: Vec<_> = IDEAS
            .iter()
            .map(|idea| {
                let idea = Words::of(idea);
                Button::new(idea)
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        Field::put(&this.forms.composer, idea, cx);
                    }))
            })
            .collect();
        let page = div()
            .w_full()
            // The middle of the page, or its top when it does not fit.
            .my_auto()
            .flex()
            .flex_none()
            .flex_col()
            .items_center()
            .gap(Measure::space(8.0))
            .child(Nav::heading(cx, t!("What should we build?")))
            .child(Nav::note(cx, hint))
            .child(
                Button::new(t!("Set up a new app"))
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.open_setup(AppSetup::default(), None, cx);
                    })),
            )
            .child(
                div()
                    .w_full()
                    .max_w(px(640.0))
                    .mt(Measure::space(16.0))
                    .flex()
                    .flex_col()
                    .gap(Measure::space(8.0))
                    .child(self.composer(false, cx))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap(Measure::space(6.0))
                            .children(ideas),
                    ),
            );
        ScrollArea::down("new-chat")
            .bar_outside(Frame::BESIDE)
            .child(page)
            .into_any_element()
    }

    pub(super) fn chat_page(&mut self, id: &str, cx: &mut Context<Self>) -> AnyElement {
        let Some(chat) = self.chats.iter().find(|chat| chat.id == id).cloned() else {
            self.page = Page::NewChat;
            return div().into_any_element();
        };
        let busy = self.turns.contains_key(id);
        let servers: Vec<_> = self
            .servers
            .get(id)
            .into_iter()
            .flatten()
            .map(|(name, status)| {
                let variant = if status == "connected" {
                    BadgeVariant::Secondary
                } else {
                    BadgeVariant::Destructive
                };
                Badge::new(format!("{name}: {status}")).variant(variant)
            })
            .collect();
        // Under the title: there can be more of them than a line holds.
        let servers = (!servers.is_empty()).then(|| {
            div()
                .flex()
                .flex_wrap()
                .gap(Measure::space(8.0))
                .children(servers)
        });
        let doomed = id.to_owned();
        let header = div()
            .flex_none()
            .flex()
            .items_center()
            .gap(Measure::space(8.0))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .child(Nav::title(cx, chat.title.clone())),
            )
            .children((!busy).then(|| {
                Button::new(t!("Delete"))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.delete_chat(&doomed, cx);
                    }))
            }));
        let entries = chat
            .entries
            .iter()
            .enumerate()
            .map(|(index, entry)| Row { entry, index }.show(cx));
        let transcript = ScrollArea::down("transcript")
            .bar_outside(Frame::BESIDE)
            .track(&self.chat_scroll)
            .child(
                div()
                    .max_w(px(760.0))
                    .flex()
                    .flex_col()
                    .gap(Measure::space(10.0))
                    .py(Measure::space(8.0))
                    .children(entries)
                    .children(busy.then(|| {
                        div()
                            .flex()
                            .items_center()
                            .gap(Measure::space(8.0))
                            .child(Spinner::new().size(14.0))
                            .child(Nav::note(cx, t!("Working…")))
                    })),
            );
        div()
            .size_full()
            .flex()
            .child(
                // Out to where the transcript's own bar stands beside it.
                div()
                    .flex_1()
                    .min_w_0()
                    .mr(px(-Frame::BESIDE))
                    .flex()
                    .child(
                        ScrollArea::down("chat")
                            .track(&self.page_scroll)
                            .gap(Measure::space(8.0))
                            .pr(px(Frame::BESIDE))
                            .child(header)
                            .children(servers)
                            .child(Frame::list(transcript))
                            .child(self.composer(busy, cx)),
                    ),
            )
            .into_any_element()
    }
}
