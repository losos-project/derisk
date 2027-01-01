//! The page's header, with Save and Revert while there is something to save,
//! and the dialog for an error.

use derisk_words::t;
use gpui::{AnyElement, Context, Div, IntoElement};
use mcsapi_components_gpui::{Button, ButtonVariant, ErrorDialog};

use super::SettingsWindow;
use derisk_gpui_kit::frame::Frame;

impl SettingsWindow {
    pub(super) fn header(&self, cx: &mut Context<Self>) -> Div {
        let page = self.app.page;
        let dirty = self.app.is_dirty();
        let said = if dirty {
            t!("Unsaved changes")
        } else {
            // An error has its own dialog, so the line does not repeat it.
            let status = self.app.status().filter(|_| self.app.error().is_none());
            status.unwrap_or_default()
        };
        let line = Frame::facts([page.description().to_owned(), said.to_owned()]);
        let buttons = if dirty {
            Self::buttons(cx).into()
        } else {
            Vec::new()
        };
        Frame::header(cx, self.phone, page.label(), line, buttons)
    }

    fn buttons(cx: &mut Context<Self>) -> [AnyElement; 2] {
        let revert = Button::new(t!("Revert"))
            .variant(ButtonVariant::Outline)
            .on_click(cx.listener(|this, _, _, cx| this.revert(cx)));
        let save = Button::new(t!("Save")).on_click(cx.listener(|this, _, _, cx| this.save(cx)));
        [revert.into_any_element(), save.into_any_element()]
    }

    /// Opens the dialog for the app's error, if it has one. Closing it
    /// dismisses the error.
    pub(super) fn show_error(&self, cx: &mut Context<Self>) {
        let Some(error) = self.app.error() else {
            return;
        };
        let this = cx.weak_entity();
        let dialog = ErrorDialog::new(error)
            .title(t!("Settings"))
            .on_close(move |cx| {
                this.update(cx, |this, cx| {
                    this.app.dismiss_error();
                    cx.notify();
                })
                .ok();
            });
        if let Err(error) = dialog.open(cx) {
            tracing::warn!("opening the error dialog: {error}");
        }
    }
}
