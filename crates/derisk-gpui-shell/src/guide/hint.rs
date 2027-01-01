//! The keys that may follow a shortcut's first ones, as Emacs' which-key and
//! Zed show them.

use derisk_words::t;
use gpui::{
    Context, InteractiveElement as _, IntoElement, ParentElement, Render, Role, Styled, Window,
    div, px,
};

use super::{Hint, PADDING, parts::Parts};
use crate::{
    bar::look::Look,
    overlay::{Answers, Fit, Overlay, Title},
};
use derisk_gpui_kit::{frame::Frame, say::Named};

/// The window's root. Nothing in it can be pressed.
pub struct HintView(Option<Hint>);

impl Overlay for HintView {
    type Ask = Hint;
    type Reply = ();
    const NAME: &'static str = "hint";

    fn new(_: Answers<()>, _: &mut Context<Self>) -> Self {
        Self(None)
    }

    fn show(&mut self, hint: Option<Hint>, _: &mut Window, cx: &mut Context<Self>) {
        self.0 = hint;
        cx.notify();
    }
}

impl HintView {
    /// How wide the column with the keys is.
    const KEYS: f32 = 96.0;

    /// The title of the window once hint `id` is drawn in it.
    #[must_use]
    pub fn title(id: u64) -> String {
        Title::of::<Self>(&id.to_string())
    }
}

impl Render for HintView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = Look::new(true, 0.0, cx);
        let root = Parts::root(&look, cx);
        let Some(hint) = &self.0 else {
            return root;
        };
        let quiet = look.ink.opacity(0.6);
        let (monospace, _) = Frame::monospace(cx);
        let typed = div().font_family(monospace).text_color(look.strong);
        let rows = hint.next.iter();
        let id = hint.id;
        root.child(
            div()
                .id("hint")
                .named(Role::Tooltip, t!("%{typed}, then", typed = hint.typed))
                .relative()
                .flex_none()
                .w(px(hint.width - 2.0 * PADDING))
                .flex()
                .flex_col()
                .gap(px(Parts::GAP))
                .child(
                    div()
                        .h(px(18.0))
                        .mb(px(4.0))
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(typed.child(hint.typed.clone()))
                        .child(div().text_color(quiet).child("then")),
                )
                .children(rows.map(|keys| Parts::row(keys, Self::KEYS, &look, cx)))
                .child(
                    div()
                        .pt(px(4.0))
                        .text_size(px(9.0))
                        .text_color(quiet)
                        .child(t!("Esc to cancel")),
                )
                .child(Fit::around(PADDING, move || Self::title(id))),
        )
    }
}
