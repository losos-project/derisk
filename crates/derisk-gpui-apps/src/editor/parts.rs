//! The pieces of the editor's page: header, discard question, find bar and
//! action bar.

use std::path::PathBuf;

use derisk_editor::Pending;
use gpui::{AnyElement, Context, Entity, IntoElement, ParentElement, Styled, div, px};
use mcsapi_components_gpui::{Button, ButtonVariant, Input, TextInput, Tokens};

use super::Editor;
use derisk_gpui_kit::frame::Frame;

impl Editor {
    pub(super) fn header(&self, phone: bool, cx: &mut Context<Self>) -> AnyElement {
        let description = match self.app.document.path() {
            Some(path) => path
                .parent()
                .map_or_else(String::new, |p| p.display().to_string()),
            None => "Not saved yet".to_owned(),
        };
        let find = if self.app.show_find {
            ButtonVariant::Secondary
        } else {
            ButtonVariant::Ghost
        };
        let actions = vec![
            Button::new("Open")
                .variant(ButtonVariant::Outline)
                .on_click(cx.listener(|this, _, _, cx| {
                    let path = PathBuf::from(this.app.location.trim());
                    this.request(Pending::Open(path), cx);
                }))
                .into_any_element(),
            Button::new("New")
                .variant(ButtonVariant::Outline)
                .on_click(cx.listener(|this, _, _, cx| this.request(Pending::New, cx)))
                .into_any_element(),
            Button::new("Find")
                .variant(find)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.app.show_find = !this.app.show_find;
                    cx.notify();
                }))
                .into_any_element(),
        ];
        Frame::header(cx, phone, self.app.document.name(), description, actions).into_any_element()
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
                        .on_click(cx.listener(|this, _, _, cx| {
                            let count = this
                                .app
                                .document
                                .replace_all(&this.app.find.clone(), &this.app.replace.clone());
                            this.app.status = Some(format!("Replaced {count} match(es)"));
                            this.sync(cx);
                        })),
                )
                .children(matches)
                .into_any_element(),
        )
    }

    pub(super) fn action_bar(&self, cx: &mut Context<Self>) -> AnyElement {
        let t = Tokens::get(cx);
        let dirty = self.app.document.is_dirty();
        let mut status: Vec<AnyElement> = Vec::new();
        if dirty {
            status.push(
                div()
                    .text_color(t.primary)
                    .child("Unsaved changes")
                    .into_any_element(),
            );
        } else if let Some(message) = self.app.status().filter(|_| self.app.error().is_none()) {
            status.push(div().child(message.to_owned()).into_any_element());
        }
        let (line, column) = self.app.document.line_column(self.app.cursor);
        status.push(
            Frame::note(
                cx,
                format!(
                    "Line {line}, column {column} · {} lines",
                    self.app.document.text.lines().count().max(1)
                ),
            )
            .into_any_element(),
        );
        let buttons = vec![
            Button::new("Revert")
                .variant(ButtonVariant::Outline)
                .enabled(dirty && self.app.document.path().is_some())
                .on_click(cx.listener(|this, _, _, cx| {
                    this.app.document.revert();
                    this.app.status = Some(format!("Reverted {}", this.app.document.name()));
                    this.sync(cx);
                }))
                .into_any_element(),
            Button::new("Save")
                .enabled(self.app.can_save())
                .on_click(cx.listener(|this, _, _, cx| this.save(cx)))
                .into_any_element(),
        ];
        Frame::action_bar(cx, status, buttons).into_any_element()
    }
}
