//! What the person said, and the window they say it in.

use std::{cell::RefCell, rc::Rc};

use derisk_gpui_kit::{Needed as _, ThemeWatch};
use gpui::{App, Context, Render, Window};
use mcsapi_components_gpui::NativeDialog;

/// The place for an answer, which stays empty when the dialog is closed.
#[derive(Debug)]
pub struct Said<A>(Rc<RefCell<Option<A>>>);

impl<A> Clone for Said<A> {
    fn clone(&self) -> Self {
        Self(Rc::clone(&self.0))
    }
}

impl<A> Default for Said<A> {
    fn default() -> Self {
        Self(Rc::default())
    }
}

impl<A: 'static> Said<A> {
    /// Takes `answer` for the person's, and closes the dialog.
    pub(crate) fn say(&self, answer: A, window: &mut Window) {
        *self.0.borrow_mut() = Some(answer);
        window.remove_window();
    }

    /// The answer, if there is one.
    #[must_use]
    pub fn take(&self) -> Option<A> {
        self.0.borrow_mut().take()
    }

    /// Opens `dialog` with the view that `build` makes, and waits until the
    /// person has answered it or closed it.
    pub(crate) fn in_window<V: Render + 'static>(
        dialog: NativeDialog,
        build: impl FnOnce(Self, &mut Window, &mut Context<V>) -> V + 'static,
    ) -> Option<A> {
        let said = Self::default();
        let answer = said.clone();
        gpui_platform::application()
            .with_assets(mcsapi_components_gpui::Assets::new())
            .run(move |cx: &mut App| {
                mcsapi_components_gpui::bind_text_input_keys(cx);
                mcsapi_components_gpui::bind_menu_keys(cx);
                ThemeWatch::default().follow(cx);
                let opened = dialog.open(cx, move |window, cx| build(answer, window, cx));
                opened.needed("dialog", cx);
                cx.activate(true);
            });
        said.take()
    }
}
