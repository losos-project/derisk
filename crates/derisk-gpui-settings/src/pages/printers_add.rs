//! The part of the Printers page that adds printers: the ones on the
//! network, and one whose address is typed.

use derisk_system_settings::printers::nearby::Nearby;
use derisk_words::t;
use gpui::{AnyElement, Context, Div, IntoElement, ParentElement, Styled, div};
use mcsapi_components_gpui::{
    Button, ButtonSize, ButtonVariant, Collapsible, Input, Measure, Spinner,
};

use crate::{SettingsWindow, field::Field};
use derisk_gpui_kit::frame::Frame;

impl SettingsWindow {
    pub(super) fn more_printers(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let look = if self.printers.looking() {
            Spinner::new().into_any_element()
        } else {
            Button::new(t!("Look again"))
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Sm)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.printers.look();
                    cx.notify();
                }))
                .into_any_element()
        };
        let head = div()
            .flex()
            .items_center()
            .gap(Measure::space(12.0))
            .child(Self::heading(t!("Nearby")))
            .child(look);
        let mut parts = vec![head.into_any_element()];
        for found in self.printers.nearby() {
            parts.push(self.nearby_printer(found, cx).into_any_element());
        }
        parts.push(self.printer_address(cx).into_any_element());
        Self::section(parts)
            .gap(Measure::space(12.0))
            .into_any_element()
    }

    /// A printer on the network, which opens to the button that adds it.
    fn nearby_printer(&self, found: Nearby, cx: &mut Context<Self>) -> Collapsible {
        let (name, place) = (found.name().to_owned(), found.place().to_owned());
        let add = Button::new(t!("Add"))
            .id(format!("add-{name}"))
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Sm)
            .enabled(self.printers.busy().is_none())
            .on_click(cx.listener(move |this, _, _, cx| {
                this.printers.add(found.clone());
                cx.notify();
            }));
        let line = Frame::actions(format!("nearby-{name}"), name, [add]);
        if place.is_empty() {
            return line;
        }
        line.detail(place)
    }

    /// The field for a printer that does not say it is there.
    fn printer_address(&mut self, cx: &mut Context<Self>) -> Div {
        let input = self.field(Field::PrinterAddress, cx);
        let typed = Nearby::typed(&self.typed(Field::PrinterAddress, cx));
        let add = Button::new(t!("Add"))
            .id("add-address")
            .enabled(typed.is_some() && self.printers.busy().is_none())
            .on_click(cx.listener(move |this, _, _, cx| {
                if let Some(printer) = typed.clone() {
                    this.printers.add(printer);
                    this.type_into(Field::PrinterAddress, String::new(), cx);
                }
                cx.notify();
            }));
        div()
            .flex()
            .items_center()
            .gap(Measure::space(8.0))
            .child(Input::new(&input).width(self.room.fit(280.0)))
            .child(add)
    }
}
