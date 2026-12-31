//! The pieces of the editor's page: header, location, discard question and
//! find bar.

use std::path::PathBuf;

use derisk_editor::Pending;
use gpui::{AnyElement, Context, Div, Entity, IntoElement, ParentElement, Styled, div, px};
use mcsapi_components_gpui::{Button, ButtonVariant, Input, TextInput, Tokens};

use super::Editor;
use derisk_gpui_kit::frame::Frame;

impl Editor {
    /// The document's name, and under it where it is, whether it is saved
    /// and where the cursor is.
    pub(super) fn header(&self, phone: bool, cx: &mut Context<Self>) -> AnyElement {
        let document = &self.app.document;
        let folder = match document.path() {
            Some(path) => path
                .parent()
                .map_or_else(String::new, |p| p.display().to_string()),
            None => "Not saved yet".to_owned(),
        };
        let said = if document.is_dirty() {
            "Unsaved changes"
        } else {
            let status = self.app.status().filter(|_| self.app.error().is_none());
            status.unwrap_or_default()
        };
        let (line, column) = document.line_column(self.app.cursor);
        let lines = match document.text.lines().count() {
            0 | 1 => "1 line".to_owned(),
            count => format!("{count} lines"),
        };
        let place = format!("Line {line}, column {column} · {lines}");
        let description = Frame::facts([folder, said.to_owned(), place]);
        Frame::header(cx, phone, document.name(), description, Vec::new()).into_any_element()
    }

    /// Where Save writes, and Open for the file that is typed there.
    pub(super) fn location(&self, cx: &mut Context<Self>) -> Div {
        let open = Button::new("Open")
            .variant(ButtonVariant::Outline)
            .on_click(cx.listener(|this, _, _, cx| {
                let path = PathBuf::from(this.app.location.trim());
                this.request(Pending::Open(path), cx);
            }));
        div()
            .flex_none()
            .flex()
            .items_center()
            .gap(px(8.0))
            .child("Location")
            .child(div().flex_1().child(Input::new(&self.location)))
            .child(open)
    }

    pub(super) fn confirmation(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        self.app.confirm_discard.as_ref()?;
        let t = Tokens::get(cx);
        Some(
            Frame::striped_card(
                cx,
                t.destructive,
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .p(px(16.0))
                    .child(
                        div()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .child(format!("Discard changes to {}?", self.app.document.name())),
                    )
                    .child(Frame::note(
                        cx,
                        "What you changed since it was last saved is lost.",
                    ))
                    .child(
                        div()
                            .flex()
                            .gap(px(8.0))
                            .child(
                                Button::new("Discard")
                                    .variant(ButtonVariant::Destructive)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        if let Some(pending) = this.app.confirm_discard.clone() {
                                            this.request(pending, cx);
                                        }
                                    })),
                            )
                            .child(
                                Button::new("Keep editing")
                                    .variant(ButtonVariant::Outline)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.app.confirm_discard = None;
                                        cx.notify();
                                    })),
                            ),
                    ),
            )
            .into_any_element(),
        )
    }

    pub(super) fn find_bar(&self, phone: bool, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.app.show_find {
            return None;
        }
        let matches = (!self.app.find.is_empty()).then(|| {
            Frame::note(
                cx,
                format!("{} match(es)", self.app.document.find(&self.app.find).len()),
            )
        });
        let field = |input: &Entity<TextInput>| {
            let wrapper = div().flex_1().min_w(px(if phone { 240.0 } else { 160.0 }));
            wrapper.child(Input::new(input))
        };
        Some(
            Frame::card(cx)
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(8.0))
                .p(px(8.0))
                .child(field(&self.find))
                .child(field(&self.replace))
                .child(
                    Button::new("Replace all")
                        .variant(ButtonVariant::Outline)
                        .on_click(cx.listener(|this, _, _, cx| this.replace_all(cx))),
                )
                .children(matches)
                .into_any_element(),
        )
    }
}
