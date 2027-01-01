//! The page of an artifact the agent made: an app to run, or a file.

use derisk_gpui_kit::frame::Frame;
use derisk_words::t;
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled as _, div};
use mcsapi_components_gpui::{Button, ButtonSize, ButtonVariant, Measure, ScrollArea};

use super::{Agent, Page, RightTab, nav::Nav};
use derisk_agent_core::store::ArtifactKind;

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
                    .gap(Measure::space(8.0))
                    .child(Nav::code(cx, source.label()))
                    .child(
                        div()
                            .flex()
                            .child(Button::new(t!("Run it")).on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.run_preview(&source);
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
                    .gap(Measure::space(8.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(Measure::space(6.0))
                            .child(Nav::file_icon(cx, &self.glyphs, path))
                            .child(Nav::code(cx, target.clone()).min_w_0()),
                    )
                    .child(
                        div().flex().child(
                            Button::new(t!("Open"))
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
        let made = t!(
            "Made %{created}",
            created = artifact.created.format("%Y-%m-%d %H:%M UTC")
        );
        let made = match chat {
            None => Nav::note(cx, made).into_any_element(),
            Some(chat_id) => {
                let open = Button::new(t!("Open its chat"))
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.page = Page::Chat(chat_id.clone());
                        this.scroll_to_end();
                        cx.notify();
                    }));
                Frame::actions(format!("made-{id}"), made, [open]).into_any_element()
            }
        };
        ScrollArea::down("artifact-scroll")
            .bar_outside(Frame::BESIDE)
            .gap(Measure::space(8.0))
            .child(Nav::heading(cx, artifact.title.clone()))
            .child(made)
            .child(body)
            .into_any_element()
    }

    fn file_contents(path: &std::path::Path, cx: &Context<Self>) -> AnyElement {
        match std::fs::read(path) {
            Ok(bytes) if bytes.len() <= SHOWN_BYTES => match String::from_utf8(bytes) {
                Ok(text) => Nav::code(cx, text).into_any_element(),
                Err(_) => Nav::note(cx, t!("Not text; open it to view.")).into_any_element(),
            },
            Ok(_) => {
                Nav::note(cx, t!("Too large to show here; open it to view.")).into_any_element()
            }
            Err(error) => Nav::note(cx, t!("Can't read it: %{error}", error)).into_any_element(),
        }
    }
}
