//! Files as a GPUI view.
//!
//! Browsing, selection, the clipboard and the trash come from
//! `derisk-files`; this draws them in the shared frame.

mod bars;
mod drives;
mod listing;
mod open_with;
mod render;
mod sidebar;
mod systems;

use std::path::PathBuf;

use derisk_files::{Browser, FilesApp, Opener};
use derisk_gpui_kit::glyph::Glyphs;
use gpui::{AppContext as _, Context, Entity, Focusable as _, Subscription, Window};
use mcsapi_components_gpui::TextInput;

/// The Files window's root view.
pub struct Files {
    app: FilesApp,
    location: Entity<TextInput>,
    filter: Entity<TextInput>,
    prompt: Entity<TextInput>,
    glyphs: Glyphs,
    /// Whether a drive or a system is being opened, or a drive ejected.
    busy: bool,
    _subscriptions: Vec<Subscription>,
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
        let location = cx.new(|cx| TextInput::new(cx).with_text(app.location.as_str()));
        let filter = cx.new(|cx| TextInput::new(cx).placeholder("Filter"));
        let prompt = cx.new(TextInput::new);
        let subscriptions = vec![
            cx.observe(&location, |this: &mut Self, input, cx| {
                input.read(cx).text().clone_into(&mut this.app.location);
                cx.notify();
            }),
            cx.observe(&filter, |this: &mut Self, input, cx| {
                if let Some(browser) = &mut this.app.browser {
                    input.read(cx).text().clone_into(&mut browser.filter);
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
        window.set_window_title("Files");
        Self::watch_drives(cx);
        Self::watch_systems(cx);
        Self {
            app,
            location,
            filter,
            prompt,
            glyphs: Glyphs::default(),
            busy: false,
            _subscriptions: subscriptions,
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
            if enter {
                self.submit(window, cx);
            } else {
                self.app.prompt = None;
                self.sync(cx);
            }
            return true;
        }
        if enter && self.location.focus_handle(cx).is_focused(window) {
            let target = PathBuf::from(&self.app.location);
            self.app.go(|b| b.navigate(target));
            self.sync(cx);
            return true;
        }
        false
    }

    /// Does what the prompt asks.
    pub(super) fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some((drive, password)) = self.app.take_password() {
            self.prompt.update(cx, |input, cx| input.set_text("", cx));
            self.open_drive(drive, Some(password), window, cx);
            return;
        }
        self.app.submit_prompt();
        self.sync(cx);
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
        cx.notify();
    }

    pub(super) fn action(&mut self, action: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.app.run_action(Some(action));
        self.show_prompt(window, cx);
    }

    /// Shows the prompt that the app has open, if any, ready to be typed in.
    pub(super) fn show_prompt(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.sync(cx);
        if self.app.prompt.is_some() {
            self.prompt.update(cx, |input, cx| input.focus(window, cx));
        }
    }
}
