//! The dialog that asks before something is lost.

use derisk_words::t;
use gpui::{
    Context, Div, FocusHandle, InteractiveElement as _, KeyDownEvent, ParentElement as _,
    SharedString, Styled as _, Window, div, px,
};
use mcsapi_components_gpui::{Button, ButtonVariant, Dialog, Measure};

/// What is asked, what is lost with it, and the word for doing it.
#[derive(Clone, Debug)]
pub struct Question {
    title: SharedString,
    loss: SharedString,
    verb: SharedString,
    back: SharedString,
    variant: ButtonVariant,
}

impl Question {
    /// Asks `title`, says what is lost, and offers `verb` beside Cancel.
    pub fn new(
        title: impl Into<SharedString>,
        loss: impl Into<SharedString>,
        verb: impl Into<SharedString>,
    ) -> Self {
        Self {
            title: title.into(),
            loss: loss.into(),
            verb: verb.into(),
            back: t!("Cancel").into(),
            variant: ButtonVariant::Destructive,
        }
    }

    /// Nothing is lost by saying yes, and `back` is what saying no does.
    #[must_use]
    pub fn harmless(mut self, back: impl Into<SharedString>) -> Self {
        self.back = back.into();
        self.variant = ButtonVariant::Default;
        self
    }

    /// The dialog. Its button does `yes`; the one beside it, Escape and a click beside
    /// it do `no`.
    pub fn dialog<V: 'static>(
        self,
        window: &mut Window,
        cx: &mut Context<V>,
        yes: impl Fn(&mut V, &mut Context<V>) + 'static,
        no: fn(&mut V, &mut Context<V>),
    ) -> Dialog {
        let cancel = Button::new(self.back)
            .variant(ButtonVariant::Outline)
            .on_click(cx.listener(move |this, _, _, cx| {
                no(this, cx);
                cx.notify();
            }));
        let go_on = Button::new(self.verb)
            .id("question-yes")
            .variant(self.variant)
            .on_click(cx.listener(move |this, _, _, cx| {
                yes(this, cx);
                cx.notify();
            }));
        let this = cx.weak_entity();
        Dialog::new(true, self.title)
            .description(self.loss)
            .on_close(move |_, cx| {
                this.update(cx, |this, cx| {
                    no(this, cx);
                    cx.notify();
                })
                .ok();
            })
            .child(
                Self::column()
                    .track_focus(&Self::keyboard(window, cx))
                    .on_key_down(cx.listener(move |this, event: &KeyDownEvent, _, cx| {
                        if event.keystroke.key == "escape" {
                            no(this, cx);
                            cx.notify();
                        }
                    }))
                    .child(Self::buttons().child(cancel).child(go_on)),
            )
    }

    /// What a dialog holds, as wide as the dialog is inside its padding.
    #[must_use]
    pub fn column() -> Div {
        div()
            .w(px(370.0))
            .flex()
            .flex_col()
            .gap(Measure::space(12.0))
    }

    /// The row of buttons that ends a dialog.
    #[must_use]
    pub fn buttons() -> Div {
        div().flex().justify_end().gap(Measure::space(8.0))
    }

    /// Takes the keyboard from what is under the dialog, which must not get
    /// what is typed meanwhile. Who had it gets it back from
    /// [`Menus::keep_keyboard`](crate::menus::Menus::keep_keyboard).
    fn keyboard<V: 'static>(window: &mut Window, cx: &mut Context<V>) -> FocusHandle {
        let own = window.use_keyed_state("question", cx, |_, cx| cx.focus_handle());
        let own = own.read(cx).clone();
        if !own.contains_focused(window, cx) {
            window.focus(&own, cx);
        }
        own
    }
}
