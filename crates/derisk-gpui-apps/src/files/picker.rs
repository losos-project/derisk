//! Files as the file picker of an app: how it opens, what its keys do, and
//! how it answers.

use std::{cell::RefCell, path::Path, rc::Rc};

use derisk_file_choice::{Answer, Request, What};
use derisk_files::{FilesApp, Picking, picking::LastFolder};
use derisk_gpui_kit::Question;
use derisk_icons::FileTypes;
use derisk_words::t;
use gpui::{AnyWindowHandle, App, AppContext as _, Context, Entity, Focusable as _, Window};
use mcsapi_components_gpui::{Dialog, TextInput};

use super::Files;

/// Where the answer is put before the window closes.
pub type Picked = Rc<RefCell<Option<Answer>>>;

/// What a picker has besides Files.
pub(super) struct Picker {
    /// The name a file is saved under.
    pub(super) name: Entity<TextInput>,
    window: AnyWindowHandle,
    picked: Picked,
}

impl Files {
    /// Files as the picker for `request`. The window closes with the answer
    /// in `picked`, or with nothing in it when the person cancels.
    pub fn choosing(
        request: Request,
        picked: Picked,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let is_saving = request.what == What::Save;
        let picking = Picking::new(request, FileTypes::installed(), LastFolder::of_person());
        window.set_window_title(picking.title());
        let name = cx.new(|cx| {
            let input = TextInput::new(cx).placeholder(t!("Name")).label(t!("Name"));
            input.with_text(picking.name.as_str())
        });
        let mut files = Self::of(FilesApp::picker(picking), window, cx);
        let typed = cx.observe(&name, |this: &mut Self, input, cx| {
            if let Some(picking) = &mut this.app.picking {
                input.read(cx).text().clone_into(&mut picking.name);
            }
            cx.notify();
        });
        files.subscriptions.push(typed);
        if is_saving {
            name.update(cx, |input, cx| input.focus(window, cx));
            // Only a field that was drawn knows what it is told to select.
            cx.on_next_frame(window, |this, window, cx| this.select_stem(window, cx));
        }
        files.picker = Some(Picker {
            name,
            window: window.window_handle(),
            picked,
        });
        files
    }

    /// Selects the name without its ending, which typing then replaces.
    fn select_stem(&self, window: &mut Window, cx: &mut App) {
        let Some(picking) = &self.app.picking else {
            return;
        };
        let ending = Path::new(&picking.name).extension();
        let ending = ending.map_or(0, |ending| ending.to_string_lossy().chars().count() + 1);
        let less = std::iter::repeat_n("mcsapi_text_input::SelectLeft", ending);
        for step in std::iter::once("mcsapi_text_input::SelectAll").chain(less) {
            if let Ok(step) = cx.build_action(step, None) {
                window.dispatch_action(step, cx);
            }
        }
    }

    /// Opens the folder at `path`, or the file there with its app. A picker
    /// hands the file over instead.
    pub(super) fn open(&mut self, path: &Path, cx: &mut Context<Self>) {
        if self.picker.is_none() || derisk_sys::fs::is_dir(path) {
            self.app.activate(path);
            return;
        }
        self.app.press(path, false);
        let pressed = self.app.browser.as_ref();
        if pressed.is_some_and(|browser| browser.is_selected(path)) {
            self.accept(cx);
        }
    }

    /// Hands over what is picked and closes, unless there is more to do.
    pub(super) fn accept(&mut self, cx: &mut Context<Self>) {
        let answer = self.app.accept();
        self.hand_over(answer, cx);
        self.sync(cx);
    }

    fn hand_over(&self, answer: Option<Answer>, cx: &mut App) {
        if let (Some(answer), Some(picker)) = (answer, &self.picker) {
            picker.picked.replace(Some(answer));
            self.close(cx);
        }
    }

    /// Closes the window, once whatever it is doing now is done.
    pub(super) fn close(&self, cx: &mut App) {
        if let Some(window) = self.picker.as_ref().map(|picker| picker.window) {
            cx.defer(move |cx| {
                let closed = window.update(cx, |_, window, _| window.remove_window());
                // The person was faster.
                closed.ok();
            });
        }
    }

    /// Handles Enter (`enter`) or Escape in a picker, outside its dialogs.
    /// Whether it used the key.
    pub(super) fn picker_key(
        &mut self,
        enter: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(picker) = self.picker.as_ref().filter(|_| !self.is_asking()) else {
            return false;
        };
        let in_name = picker.name.focus_handle(cx).is_focused(window);
        let in_address = self.location.focus_handle(cx).is_focused(window);
        let browser = self.app.browser.as_ref();
        // There Enter goes to what is typed, and Escape first drops it.
        let is_typing = in_address
            && (enter
                || browser.is_some_and(|browser| {
                    self.app.location != browser.cwd().display().to_string()
                }));
        // A button or a box that has the keyboard has its own use for it.
        if is_typing || !(in_name || in_address || self.focus.is_focused(window)) {
            return false;
        }
        if enter {
            self.accept(cx);
        } else {
            self.close(cx);
        }
        true
    }

    /// Puts the name in its field after a change that did not come from
    /// typing.
    pub(super) fn sync_name(&self, cx: &mut Context<Self>) {
        if let (Some(picker), Some(picking)) = (&self.picker, &self.app.picking) {
            picker.name.update(cx, |input, cx| {
                if input.text() != picking.name {
                    input.set_text(picking.name.as_str(), cx);
                }
            });
        }
    }

    /// Asks before a file that is there already is replaced.
    pub(super) fn replace_dialog(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Dialog> {
        let file = self.app.picking.as_ref()?.replacing.as_ref()?;
        let name = file.file_name().unwrap_or_default().to_string_lossy();
        let question = Question::new(
            t!("Replace “%{name}”?", name = name),
            t!("A file with this name is there already. What is in it will be lost."),
            t!("Replace"),
        );
        let yes = |this: &mut Self, cx: &mut Context<Self>| {
            let answer = this.app.replace();
            this.hand_over(answer, cx);
        };
        Some(question.dialog(window, cx, yes, |this, _| {
            if let Some(picking) = &mut this.app.picking {
                picking.replacing = None;
            }
        }))
    }
}
