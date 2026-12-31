//! The Text Editor as a GPUI view.
//!
//! The file model, find and replace, and the errors come from
//! `derisk-editor`; this draws them in the shared frame.

use std::path::PathBuf;

mod menus;
mod parts;
mod render;

use derisk_editor::{EditorApp, Pending};
use derisk_gpui_kit::menus::Menus;
use gpui::{AppContext as _, Context, Entity, Focusable as _, Subscription, Window};
use mcsapi_components_gpui::TextInput;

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
        let mut subscriptions = vec![
            // Typing goes to the field; the document follows it, with the
            // cursor the status line reports.
            cx.observe(&text, |this: &mut Self, text, cx| {
                let field = text.read(cx);
                if field.text() != this.app.document.text {
                    field.text().clone_into(&mut this.app.document.text);
                }
                let byte = field.cursor().min(field.text().len());
                this.app.cursor = field.text()[..byte].chars().count();
                cx.notify();
            }),
            cx.observe(&location, |this: &mut Self, input, cx| {
                input.read(cx).text().clone_into(&mut this.app.location);
                cx.notify();
            }),
            cx.observe(&find, |this: &mut Self, input, cx| {
                input.read(cx).text().clone_into(&mut this.app.find);
                cx.notify();
            }),
            cx.observe(&replace, |this: &mut Self, input, cx| {
                input.read(cx).text().clone_into(&mut this.app.replace);
                cx.notify();
            }),
        ];
        Self::bind_keys(cx);
        subscriptions.push(Menus::keep_keyboard(text.focus_handle(cx), window, cx));
        // Tells the header where the cursor is.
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
    pub(super) fn sync(&mut self, cx: &mut Context<Self>) {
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

    pub(super) fn request(&mut self, pending: Pending, cx: &mut Context<Self>) {
        self.app.request(pending);
        self.sync(cx);
    }

    pub(super) fn save(&mut self, cx: &mut Context<Self>) {
        self.app.save();
        self.sync(cx);
    }

    /// Opens the fields to find and replace text, with the keyboard in the
    /// first, or closes them.
    fn toggle_find(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.app.show_find = !self.app.show_find;
        let to = if self.app.show_find {
            &self.find
        } else {
            &self.text
        };
        window.focus(&to.focus_handle(cx), cx);
        cx.notify();
    }

    fn replace_all(&mut self, cx: &mut Context<Self>) {
        let (find, replace) = (self.app.find.clone(), self.app.replace.clone());
        let count = self.app.document.replace_all(&find, &replace);
        self.app.status = Some(format!("Replaced {count} match(es)"));
        self.sync(cx);
    }
}
