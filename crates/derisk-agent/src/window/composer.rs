//! The box a message is typed in.

use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled as _, div, px};
use mcsapi_components_gpui::{
    Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, Card, Spinner, Textarea,
};

use super::{Agent, Page, nav::Nav};

impl Agent {
    pub(super) fn composer(&self, busy: bool, cx: &mut Context<Self>) -> AnyElement {
        let project = self.project();
        let action = if busy {
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(Spinner::new())
                .child(
                    Button::new("Stop")
                        .variant(ButtonVariant::Destructive)
                        .size(ButtonSize::Sm)
                        .on_click(cx.listener(|this, _, _, cx| {
                            if let Page::Chat(id) = &this.page
                                && let Some(turn) = this.turns.get_mut(id)
                            {
                                turn.stop();
                            }
                            cx.notify();
                        })),
                )
        } else {
            div().flex_none().child(
                Button::new("Send")
                    .size(ButtonSize::Sm)
                    .on_click(cx.listener(|this, _, _, cx| this.send(cx))),
            )
        };
        Card::new()
            .child(Textarea::new(&self.forms.composer).rows(3))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .children(project.map(|project| {
                        let name = Badge::new(project.name.clone());
                        let name = name.variant(BadgeVariant::Secondary);
                        div().min_w_0().child(name)
                    }))
                    .children(
                        project.map(|project| Nav::small_note(cx, project.permission_mode.label())),
                    )
                    .child(div().flex_1())
                    .child(action),
            )
            .into_any_element()
    }
}
