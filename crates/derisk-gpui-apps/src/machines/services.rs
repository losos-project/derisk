//! The machines that are the OS's own.

use derisk_words::t;
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div};
use mcsapi_components_gpui::Measure;

use super::{MachineView as _, Machines};
use derisk_gpui_kit::frame::Frame;

impl Machines {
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
                .gap(Measure::space(8.0))
                .child(Frame::dot(Frame::colour(machine.label.rgb()), 10.0))
                .child(div().flex_1().min_w_0().child(machine.name.clone()))
                .child(self.phase(machine, cx))
        });
        Some(
            Frame::group()
                .child(Frame::subheading(cx, t!("Run by LosOS")))
                .children(rows)
                .into_any_element(),
        )
    }
}
