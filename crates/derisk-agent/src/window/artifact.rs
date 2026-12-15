//! The page of an artifact the agent made: an app to run, or a file.

use gpui::{
    AnyElement, Context, InteractiveElement as _, IntoElement, ParentElement,
    StatefulInteractiveElement as _, Styled as _, div, px,
};
use mcsapi_components_gpui::{Button, ButtonSize, ButtonVariant, Card};

use super::{Agent, Page, RightTab, nav::Nav};
use crate::store::ArtifactKind;

/// The largest file the page shows.
const SHOWN_BYTES: usize = 512 * 1024;

impl Agent {
    pub(super) fn artifact_page(&mut self, id: &str, cx: &mut Context<Self>) -> AnyElement {
        let Some(artifact) = self
            .artifacts
            .iter()
            .find(|artifact| artifact.id == id)
            .cloned()
        else {
            self.page = Page::NewChat;
            return div().into_any_element();
        };
        let chat = artifact
            .chat_id
            .clone()
            .filter(|chat_id| self.chats.iter().any(|chat| &chat.id == chat_id));
        let body = match &artifact.kind {
            ArtifactKind::App { source } => {
                let source = source.clone();
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(Nav::code(cx, source.label()))
                    .child(
                        div()
                            .flex()
                            .child(Button::new("Run it").on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.run_preview(source.clone());
                                    this.right_tab = RightTab::Preview;
                                    cx.notify();
                                },
                            ))),
                    )
            }
            ArtifactKind::File { path } => {
                let target = path.display().to_string();
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(Nav::code(cx, target.clone()))
                    .child(
                        div().flex().child(
                            Button::new("Open")
                                .variant(ButtonVariant::Secondary)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    let result = Agent::open_external(&target);
                                    this.report(result);
                                    cx.notify();
                                })),
                        ),
                    )
                    .child(Self::file_contents(path, cx))
            }
        };
        div()
            .id("artifact-scroll")
            .size_full()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(Nav::heading(cx, artifact.title.clone()))
            .child(Nav::note(
                cx,
                format!("Made {}", artifact.created.format("%Y-%m-%d %H:%M UTC")),
            ))
            .children(chat.map(|chat_id| {
                Button::new("Open its chat")
                    .variant(ButtonVariant::Link)
                    .size(ButtonSize::Sm)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.page = Page::Chat(chat_id.clone());
                        this.scroll_to_end();
                        cx.notify();
                    }))
            }))
            .child(body)
            .into_any_element()
    }

    fn file_contents(path: &std::path::Path, cx: &Context<Self>) -> AnyElement {
        match std::fs::read(path) {
            Ok(bytes) if bytes.len() <= SHOWN_BYTES => match String::from_utf8(bytes) {
                Ok(text) => Card::new().child(Nav::code(cx, text)).into_any_element(),
                Err(_) => Nav::note(cx, "Not text; open it to view.").into_any_element(),
            },
            Ok(_) => Nav::note(cx, "Too large to show here; open it to view.").into_any_element(),
            Err(error) => Nav::note(cx, format!("Can't read it: {error}")).into_any_element(),
        }
    }
}
