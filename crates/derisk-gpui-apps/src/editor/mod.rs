//! The Text Editor as a GPUI view.
//!
//! The file model, find and replace, and the errors come from
//! `derisk-editor`; this draws them in the shared frame.

mod area;
mod dialogs;
mod header;
mod keys;
mod menus;
mod render;

use derisk_words::t;
use std::path::PathBuf;

use derisk_editor::EditorApp;
use derisk_gpui_kit::{RightClick, glyph::Glyphs, menus::Menus};
use gpui::{AppContext as _, Context, Entity, Focusable as _, Subscription, Window};
use mcsapi_components_gpui::TextInput;

/// The Text Editor window's root view.
pub struct Editor {
    app: EditorApp,
    text: Entity<TextInput>,
    /// The box over the text, for a path or what to find.
    location: Entity<TextInput>,
    find: Entity<TextInput>,
    replace: Entity<TextInput>,
    target: Entity<TextInput>,
    right_click: RightClick,
    glyphs: Glyphs,
    _subscriptions: Vec<Subscription>,
}

impl Editor {
    /// An editor on `path`, or an untitled document without one.
    pub fn new(path: Option<PathBuf>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let app = path.map_or_else(EditorApp::new, EditorApp::open);
        let text = cx.new(|cx| {
            TextInput::new(cx)
                .multiline(true)
                .text_size(Self::SIZE)
                .label(t!("Text"))
                .with_text(app.document.text.as_str())
        });
        let location = cx.new(|cx| {
            TextInput::new(cx)
                .placeholder(t!("Path, or what to find"))
                .with_text(app.location.as_str())
        });
        let field =
            |cx: &mut Context<Self>, holds| cx.new(|cx| TextInput::new(cx).placeholder(holds));
        let find = field(cx, t!("Find"));
        let replace = field(cx, t!("Replace with"));
        let target = field(cx, "/path/to/file.txt");
        let mut subscriptions = vec![
            // Typing goes to the field; the document follows it, with the
            // cursor the header reports.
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
                let text = input.read(cx).text();
                if text != this.app.location {
                    this.app.typed(text);
                }
                cx.notify();
            }),
            cx.observe(&find, |this: &mut Self, input, cx| {
                let text = input.read(cx).text();
                if text != this.app.find {
                    text.clone_into(&mut this.app.find);
                    text.clone_into(&mut this.app.location);
                    this.sync(cx);
                }
            }),
            cx.observe(&replace, |this: &mut Self, input, cx| {
                input.read(cx).text().clone_into(&mut this.app.replace);
            }),
            cx.observe(&target, |this: &mut Self, input, cx| {
                input.read(cx).text().clone_into(&mut this.app.target);
            }),
            Self::watch_keys(cx),
        ];
        Self::bind_keys(cx);
        subscriptions.push(Menus::keep_keyboard(text.focus_handle(cx), window, cx));
        // Tells the header where the cursor is.
        text.update(cx, |input, cx| input.focus(window, cx));
        window.set_window_title(t!("Text Editor"));
        Self {
            app,
            text,
            location,
            find,
            replace,
            target,
            right_click: RightClick::default(),
            glyphs: Glyphs::default(),
            _subscriptions: subscriptions,
        }
    }

    /// Puts the app's texts in their fields, after a change that did not
    /// come from typing there.
    pub(super) fn sync(&mut self, cx: &mut Context<Self>) {
        let fields = [
            (&self.text, &self.app.document.text),
            (&self.location, &self.app.location),
            (&self.find, &self.app.find),
            (&self.target, &self.app.target),
        ];
        for (field, text) in fields {
            field.update(cx, |input, cx| {
                if input.text() != text {
                    input.set_text(text.as_str(), cx);
                }
            });
        }
        cx.notify();
    }
}
