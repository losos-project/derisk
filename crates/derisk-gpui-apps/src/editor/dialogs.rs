//! What the editor asks: where to save, what to replace, and whether to give
//! up changes.

use derisk_editor::Asking;
use derisk_gpui_kit::Question;
use derisk_words::t;
use gpui::{Context, ParentElement as _, Styled as _, Window, div};
use mcsapi_components_gpui::{Button, ButtonVariant, Dialog, Input, Tokens};

use super::Editor;

impl Editor {
    /// The open dialog, if any.
    pub(super) fn dialog(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<Dialog> {
        if let Some(pending) = self.app.confirm_discard.clone() {
            let title = t!(
                "Discard changes to %{name}?",
                name = self.app.document.name()
            );
            let loss = t!("What you changed since it was last saved is lost.");
            let discard = move |this: &mut Self, cx: &mut Context<Self>| {
                this.request(pending.clone(), cx);
            };
            let keep = |this: &mut Self, _: &mut Context<Self>| this.app.confirm_discard = None;
            return Some(
                Question::new(title, loss, t!("Discard")).dialog(window, cx, discard, keep),
            );
        }
        let asking = self.app.asking?;
        let (title, verb, fields) = match asking {
            Asking::Target => (t!("Save as"), t!("Save"), vec![&self.target]),
            Asking::Replacement => (
                t!("Replace"),
                t!("Replace all"),
                vec![&self.find, &self.replace],
            ),
        };
        let ready = asking == Asking::Target || !self.app.find.is_empty();
        let cancel = Button::new(t!("Cancel"))
            .variant(ButtonVariant::Outline)
            .on_click(cx.listener(|this, _, _, cx| this.stop_asking(cx)));
        let go_on = Button::new(verb)
            .enabled(ready)
            .on_click(cx.listener(move |this, _, _, cx| this.submit(asking, cx)));
        let reason = self.app.error().map(|error| {
            let why = error.causes().last().map(ToString::to_string);
            let why = why.unwrap_or_else(|| error.to_string());
            div().text_color(Tokens::get(cx).destructive).child(why)
        });
        let this = cx.weak_entity();
        let dialog = Dialog::new(true, title)
            .on_close(move |_, cx| {
                this.update(cx, Self::stop_asking).ok();
            })
            .child(
                Question::column()
                    .children(fields.into_iter().map(Input::new))
                    .children(reason)
                    .child(Question::buttons().child(cancel).child(go_on)),
            );
        Some(dialog)
    }

    /// Opens the dialog `asking`, ready to be typed in.
    pub(super) fn ask(&mut self, asking: Asking, window: &mut Window, cx: &mut Context<Self>) {
        self.app.ask(asking);
        self.sync(cx);
        self.type_in_dialog(window, cx);
    }

    /// Gives the keyboard to the first field of the open dialog that still
    /// needs something.
    pub(super) fn type_in_dialog(&self, window: &mut Window, cx: &mut Context<Self>) {
        let field = match self.app.asking {
            None => return,
            Some(Asking::Target) => &self.target,
            Some(Asking::Replacement) if self.app.find.is_empty() => &self.find,
            Some(Asking::Replacement) => &self.replace,
        };
        field.update(cx, |input, cx| input.focus(window, cx));
    }
}
