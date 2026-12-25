//! How far each machine is, in the list and for the OS's own.

use derisk_machines::{Machine, Phase};
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div, px};
use mcsapi_components_gpui::Tokens;

use super::Machines;
use derisk_gpui_kit::frame::Frame;

impl Machines {
    /// The word for how far `machine` is, quiet unless it is on its way or
    /// something is wrong.
    pub(super) fn phase(&self, machine: &Machine, cx: &Context<Self>) -> gpui::Div {
        let t = Tokens::get(cx);
        let phase = self.model.phase_of(machine);
        let colour = match phase {
            Phase::Failed => t.destructive,
            Phase::Starting | Phase::ShuttingDown => t.primary,
            _ => t.muted_foreground,
        };
        div()
            .flex_none()
            .text_size(px(12.0))
            .text_color(colour)
            .child(phase.describe())
    }

    /// The machines LosOS runs parts of itself in, and how far each is.
    /// Nothing here starts or stops them: the OS does.
    pub(super) fn services(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let services = &self.model.services;
        if services.is_empty() {
            return None;
        }
        let rows = services.iter().map(|machine| {
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(Frame::dot(Frame::colour(machine.label.rgb()), 10.0))
                .child(div().flex_1().min_w_0().child(machine.name.clone()))
                .child(self.phase(machine, cx))
        });
        let card = Frame::card(cx).child(Frame::body().children(rows).child(Frame::note(
            cx,
            "LosOS starts and stops these when something needs them.",
        )));
        Some(
            div()
                .flex()
                .flex_col()
                .gap(px(12.0))
                .child(Frame::subheading(cx, "Run by LosOS"))
                .child(card)
                .into_any_element(),
        )
    }
}
