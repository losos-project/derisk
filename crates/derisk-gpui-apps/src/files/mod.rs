//! Files as a GPUI view.
//!
//! Browsing, selection, the clipboard and the trash come from
//! `derisk-files`; this draws them in the shared frame.

mod drives;
mod listing;
mod menu_items;
mod menus;
mod open_with;
mod picker;
mod picker_bar;
mod prompt;
mod render;
mod right_click;
mod sidebar;
mod systems;
mod tools;

use derisk_words::t;
use std::path::PathBuf;

use derisk_files::{Browser, FilesApp, Opener};
use derisk_gpui_kit::{RightClick, Sidebar, glyph::Glyphs};
use gpui::{AppContext as _, Context, Entity, FocusHandle, Focusable as _, Subscription, Window};
use mcsapi_components_gpui::TextInput;
pub use picker::Picked;
use picker::Picker;

/// The Files window's root view.
pub struct Files {
    app: FilesApp,
    /// The box over the listing, for a path or a filter.
    location: Entity<TextInput>,
    prompt: Entity<TextInput>,
    right_click: RightClick,
    sidebar: Sidebar,
    /// The keyboard, while it is in no text field.
    focus: FocusHandle,
    glyphs: Glyphs,
    /// Whether a drive or a system is being opened, or a drive ejected.
    busy: bool,
    /// What makes it the file picker of an app, if it is one.
    picker: Option<Picker>,
    subscriptions: Vec<Subscription>,
}

impl Files {
    /// Files on the folder `dir`, or on the home directory without one.
    pub fn new(dir: Option<PathBuf>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::with_opener(dir, Box::new(derisk_files::xdg_open), window, cx)
    }

    /// [`Files::new`] that hands the files it opens to `opener`, for a host
    /// with no `xdg-open`.
    pub fn with_opener(
        dir: Option<PathBuf>,
        opener: Opener,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        // A file on the command line opens the folder that holds it.
        let dir = dir.map(|dir| match dir.parent() {
            Some(parent) if derisk_sys::fs::is_file(&dir) => parent.to_path_buf(),
            _ => dir,
        });
        let dir = dir.unwrap_or_else(|| {
            derisk_sys::env::var_os("HOME").map_or_else(|| PathBuf::from("/"), PathBuf::from)
        });
        let app = FilesApp::new(Browser::new(dir), opener);
        window.set_window_title(t!("Files"));
        Self::of(app, window, cx)
    }

    /// The view of `app`.
    fn of(app: FilesApp, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let location = cx.new(|cx| {
            TextInput::new(cx)
                .placeholder(t!("Path or filter"))
                .with_text(app.location.as_str())
        });
        let prompt = cx.new(TextInput::new);
        let subscriptions = vec![
            cx.observe(&location, |this: &mut Self, input, cx| {
                let text = input.read(cx).text();
                if text != this.app.location {
                    this.app.typed(text);
                }
                cx.notify();
            }),
            cx.observe(&prompt, |this: &mut Self, input, cx| {
                if let Some(prompt) = &mut this.app.prompt {
                    input.read(cx).text().clone_into(&mut prompt.text);
                }
                cx.notify();
            }),
            // Enter submits the field that has the focus and Escape closes
            // the prompt. The fields bind Enter themselves, so catch the
            // keystroke before bindings are matched.
            {
                let this = cx.entity().downgrade();
                cx.intercept_keystrokes(move |event, window, cx| {
                    let key = event.keystroke.key.as_str();
                    if (key != "enter" && key != "escape") || event.keystroke.modifiers.modified() {
                        return;
                    }
                    let _ = this.update(cx, |this, cx| {
                        if this.key(key == "enter", window, cx) {
                            cx.stop_propagation();
                        }
                    });
                })
            },
        ];
        Self::bind_keys(cx);
        let focus = cx.focus_handle();
        let sidebar = Sidebar::new(&focus, cx);
        window.focus(&focus, cx);
        Self::watch_drives(cx);
        Self::watch_systems(cx);
        Self {
            app,
            location,
            prompt,
            right_click: RightClick::default(),
            sidebar,
            focus,
            glyphs: Glyphs::default(),
            busy: false,
            picker: None,
            subscriptions,
        }
    }

    /// Handles Enter (`enter`) or Escape in the field that has the focus.
    /// Whether the view used the key.
    fn key(&mut self, enter: bool, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if !enter && self.app.open_with.take().is_some() {
            cx.notify();
            return true;
        }
        if self.app.prompt.is_some() {
            if !enter {
                self.cancel_prompt(cx);
                return true;
            }
            // On a button of the dialog, Enter presses that button.
            let typing = self.is_prompt_focused(window, cx);
            if typing {
                self.submit(window, cx);
            }
            return typing;
        }
        if self.picker.is_some() && self.picker_key(enter, window, cx) {
            return true;
        }
        if self.location.focus_handle(cx).is_focused(window) {
            if enter {
                self.app.go_to_typed();
            } else {
                self.app.stop_filtering();
            }
            self.sync(cx);
            return true;
        }
        false
    }

    /// Puts the app's location and prompt text in their fields after a
    /// change that did not come from typing.
    pub(super) fn sync(&mut self, cx: &mut Context<Self>) {
        let location = self.app.location.clone();
        self.location.update(cx, |input, cx| {
            if input.text() != location {
                input.set_text(location, cx);
            }
        });
        if let Some(prompt) = &self.app.prompt {
            let (text, is_secret) = (prompt.text.clone(), prompt.kind.is_secret());
            self.prompt.update(cx, |input, cx| {
                input.set_masked(is_secret, cx);
                if input.text() != text {
                    input.set_text(text, cx);
                }
            });
        }
        self.sync_name(cx);
        cx.notify();
    }
}
