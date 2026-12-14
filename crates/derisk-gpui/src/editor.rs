//! The Text Editor as a GPUI view.
//!
//! The file model, find and replace, and the errors come from
//! `derisk-editor`; this draws them in the shared frame.

use std::path::PathBuf;

use derisk_editor::{EditorApp, Pending};
use gpui::{
    AnyElement, Context, Entity, InteractiveElement, IntoElement, ParentElement, Render,
    StatefulInteractiveElement, Styled, Subscription, Window, div, prelude::*, px,
};
use mcsapi_components_gpui::{
    Button, ButtonVariant, ErrorAlert, Input, TextInput, Textarea, Tokens,
};

use crate::frame::{self, Page};

/// The Text Editor window's root view.
pub struct Editor {
    app: EditorApp,
    text: Entity<TextInput>,
    location: Entity<TextInput>,
    find: Entity<TextInput>,
    replace: Entity<TextInput>,
    _subscriptions: Vec<Subscription>,
}

impl Editor {
    /// An editor on `path`, or an untitled document without one.
    pub fn new(path: Option<PathBuf>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let app = path.map_or_else(EditorApp::new, EditorApp::open);
        let text = cx.new(|cx| {
            TextInput::new(cx)
                .multiline(true)
                .with_text(app.document.text.as_str())
        });
        let location = cx.new(|cx| {
            TextInput::new(cx)
                .placeholder("/path/to/file.txt")
                .with_text(app.location.as_str())
        });
        let find = cx.new(|cx| TextInput::new(cx).placeholder("Find"));
        let replace = cx.new(|cx| TextInput::new(cx).placeholder("Replace with"));
        let subscriptions = vec![
            // Typing goes to the field; the document follows it, with the
            // cursor the status line reports.
            cx.observe(&text, |this: &mut Self, text, cx| {
                let field = text.read(cx);
                if field.text() != this.app.document.text {
                    this.app.document.text = field.text().to_owned();
                }
                let byte = field.cursor().min(field.text().len());
                this.app.cursor = field.text()[..byte].chars().count();
                cx.notify();
            }),
            cx.observe(&location, |this: &mut Self, input, cx| {
                this.app.location = input.read(cx).text().to_owned();
                cx.notify();
            }),
            cx.observe(&find, |this: &mut Self, input, cx| {
                this.app.find = input.read(cx).text().to_owned();
                cx.notify();
            }),
            cx.observe(&replace, |this: &mut Self, input, cx| {
                this.app.replace = input.read(cx).text().to_owned();
                cx.notify();
            }),
        ];
        text.update(cx, |input, cx| input.focus(window, cx));
        window.set_window_title("Text Editor");
        Self {
            app,
            text,
            location,
            find,
            replace,
            _subscriptions: subscriptions,
        }
    }

    /// Puts the document's text and location in their fields, after a
    /// change that did not come from typing (open, new, revert).
    fn sync(&mut self, cx: &mut Context<Self>) {
        let (text, location) = (self.app.document.text.clone(), self.app.location.clone());
        self.text.update(cx, |input, cx| {
            if input.text() != text {
                input.set_text(text, cx);
            }
        });
        self.location.update(cx, |input, cx| {
            if input.text() != location {
                input.set_text(location, cx);
            }
        });
        cx.notify();
    }

    fn request(&mut self, pending: Pending, cx: &mut Context<Self>) {
        self.app.request(pending);
        self.sync(cx);
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        self.app.save();
        self.sync(cx);
    }

    fn header(&self, phone: bool, cx: &mut Context<Self>) -> AnyElement {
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
        frame::header(cx, phone, self.app.document.name(), description, actions).into_any_element()
    }

    fn confirmation(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        self.app.confirm_discard.as_ref()?;
        let t = Tokens::get(cx);
        Some(
            frame::striped_card(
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
                    .child(frame::note(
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

    fn find_bar(&self, phone: bool, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.app.show_find {
            return None;
        }
        let matches = (!self.app.find.is_empty()).then(|| {
            frame::note(
                cx,
                format!("{} match(es)", self.app.document.find(&self.app.find).len()),
            )
        });
        let field = |input: &Entity<TextInput>| {
            let wrapper = div().flex_1().min_w(px(if phone { 240.0 } else { 160.0 }));
            wrapper.child(Input::new(input))
        };
        Some(
            frame::card(cx)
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

    fn action_bar(&self, cx: &mut Context<Self>) -> AnyElement {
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
            frame::note(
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
        frame::action_bar(cx, status, buttons).into_any_element()
    }
}

impl Render for Editor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let phone = frame::is_phone(window);
        let error = self.app.error().map(|error| {
            ErrorAlert::new(error).on_dismiss(cx.listener(|this, _: &(), _, cx| {
                this.app.error = None;
                this.app.status = None;
                cx.notify();
            }))
        });
        let (monospace, monospace_size) = frame::monospace(cx);
        let editor = frame::card(cx).flex_1().min_h_0().child(
            div()
                .id("editor-text")
                .size_full()
                .overflow_y_scroll()
                .font_family(monospace)
                .text_size(gpui::px(monospace_size))
                .child(Textarea::new(&self.text).rows(24)),
        );
        let content = div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(self.header(phone, cx))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(div().child("Location"))
                    .child(div().flex_1().child(Input::new(&self.location))),
            )
            .children(self.confirmation(cx))
            .children(self.find_bar(phone, cx))
            .children(error)
            .child(editor);
        let page = Page::new().wide().show(phone, content);
        frame::root(cx)
            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, _, cx| {
                let keys = &event.keystroke;
                if keys.modifiers.control && keys.key == "s" {
                    this.save(cx);
                } else if keys.modifiers.control && keys.key == "f" {
                    this.app.show_find = !this.app.show_find;
                    cx.notify();
                }
            }))
            .child(page)
            .child(self.action_bar(cx))
    }
}
