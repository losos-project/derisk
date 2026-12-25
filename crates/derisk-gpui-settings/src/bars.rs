//! The action bar along the bottom: unsaved changes, Save and Revert, and
//! the dialog for an error.

use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div};
use mcsapi_components_gpui::{Button, ButtonVariant, ErrorDialog, Tokens};

use super::SettingsWindow;
use derisk_gpui_kit::frame::Frame;

impl SettingsWindow {
    pub(super) fn action_bar(&self, cx: &mut Context<Self>) -> AnyElement {
        let t = Tokens::get(cx);
        let dirty = self.app.is_dirty();
        let status = if dirty {
            div().text_color(t.primary).child("Unsaved changes")
        } else {
            // An error has its own dialog, so the line does not repeat it.
            let line = self
                .app
                .status()
                .filter(|_| self.app.error().is_none())
                .unwrap_or_default();
            div().text_color(t.muted_foreground).child(line.to_owned())
        };
        let buttons = vec![
            Button::new("Revert")
                .variant(ButtonVariant::Outline)
                .enabled(dirty)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.app.revert();
                    this.fields.clear();
                    cx.notify();
                }))
                .into_any_element(),
            Button::new("Save")
                .enabled(dirty)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.app.save();
                    this.show_error(cx);
                    cx.notify();
                }))
                .into_any_element(),
        ];
        Frame::action_bar(cx, vec![status.into_any_element()], buttons).into_any_element()
    }

    /// Opens the dialog for the app's error, if it has one. Closing it
    /// dismisses the error.
    pub(super) fn show_error(&self, cx: &mut Context<Self>) {
        let Some(error) = self.app.error() else {
            return;
        };
        let this = cx.weak_entity();
        let dialog = ErrorDialog::new(error)
            .title("Settings")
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
