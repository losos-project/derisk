//! The consent dialog itself, and running it until it is answered.

use std::{cell::Cell, rc::Rc};

use gpui::{
    App, Context, FocusHandle, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use mcsapi_components_gpui::{NativeDialog, Tokens, typography};
use mcsapi_ui::dialog::{ActionRole, DialogAction};

use super::Question;
use derisk_gpui_kit::ThemeWatch;

struct Consent {
    question: Question,
    focus: FocusHandle,
    granted: Rc<Cell<bool>>,
}

impl Consent {
    fn answer(&self, granted: bool, window: &mut Window) {
        self.granted.set(granted);
        window.remove_window();
    }
}

impl Render for Consent {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = Tokens::get(cx);
        let q = &self.question;
        let mut content = div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(typography::large(&t, q.title.clone()));
        if !q.subtitle.is_empty() {
            content = content.child(typography::p(&t, q.subtitle.clone()));
        }
        if !q.body.is_empty() {
            content = content.child(typography::muted(&t, q.body.clone()));
        }
        // Declining comes first and granting is the default, so Enter
        // grants only when the person reaches for it as for any OK.
        let actions = [
            DialogAction::new(q.deny.clone(), ActionRole::Cancel),
            DialogAction::new(q.grant.clone(), ActionRole::Default),
        ];
        let this = cx.entity().downgrade();
        let row = NativeDialog::actions(&actions, move |index, window, cx| {
            let granted = *index == 1;
            let _ = this.update(cx, |this, _| this.answer(granted, window));
        })
        .mt(px(8.0));
        let content = content.child(row);
        let focus = self.focus.clone();
        let this = cx.entity().downgrade();
        NativeDialog::frame(window, cx, &focus, content, move |window, cx| {
            let _ = this.update(cx, |this, _| this.answer(false, window));
        })
    }
}

/// Shows the dialog until the person answers or closes it: `true` only
/// when they grant.
#[must_use]
pub fn ask(question: Question) -> bool {
    let granted = Rc::new(Cell::new(false));
    let answer = granted.clone();
    gpui_platform::application()
        .with_assets(mcsapi_components_gpui::Assets::new())
        .run(move |cx: &mut App| {
            mcsapi_components_gpui::bind_text_input_keys(cx);
            derisk_gpui_kit::theme::install(ThemeWatch::default().poll().unwrap_or_default(), cx);
            let title = if question.app.is_empty() {
                question.title.clone()
            } else {
                question.app.clone()
            };
            let opened = NativeDialog::new(title)
                .parent(question.parent.clone())
                .open(cx, |_, cx| Consent {
                    question,
                    focus: cx.focus_handle(),
                    granted: answer,
                });
            if let Err(error) = opened {
                tracing::error!("opening the consent dialog: {error}");
                cx.quit();
                return;
            }
            // Closing the window from the window system declines.
            cx.on_window_closed(|cx, _| cx.quit()).detach();
            cx.activate(true);
        });
    granted.get()
}
