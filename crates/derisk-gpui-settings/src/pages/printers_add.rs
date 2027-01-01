//! The part of the Printers page that adds printers: the ones on the
//! network, and one whose address is typed.

use derisk_system_settings::printers::nearby::Nearby;
use derisk_words::t;
use gpui::{AnyElement, Context, Div, IntoElement, ParentElement, Styled, div};
use mcsapi_components_gpui::{Button, ButtonSize, ButtonVariant, Input, Measure, Spinner};

use crate::{SettingsWindow, field::Field};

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

    /// A printer on the network, and the button that adds it.
    fn nearby_printer(&self, found: Nearby, cx: &mut Context<Self>) -> Div {
        let line = if found.place().is_empty() {
            found.name().to_owned()
        } else {
            format!("{} · {}", found.name(), found.place())
        };
        div()
            .flex()
            .items_center()
            .gap(Measure::space(12.0))
            .child(div().flex_1().min_w_0().truncate().child(line))
            .child(
                Button::new(t!("Add"))
                    .id(format!("add-{}", found.name()))
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .enabled(self.printers.busy().is_none())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.printers.add(found.clone());
                        cx.notify();
                    })),
            )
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
