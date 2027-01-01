//! One machine's page: its state, what it is, its apps and removing it.

use derisk_machines::{Act, Machine, remove_note};
use derisk_words::t;
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div};
use mcsapi_components_gpui::{Button, ButtonVariant, Measure};

use super::{MachineView as _, Machines};
use derisk_gpui_kit::frame::Frame;

impl Machines {
    /// The page: a machine, or what to do without one.
    pub(super) fn machine_page(&mut self, phone: bool, cx: &mut Context<Self>) -> AnyElement {
        let column = Frame::column("machines-page");
        let Some(machine) = self.model.shown() else {
            return column
                .child(self.no_machines(cx))
                .children(self.services(cx))
                .into_any_element();
        };
        // Asking a running machine for its apps is an order to the thread.
        let apps = self.model.apps_of(&machine);
        let buttons = self.machine_buttons(&machine, cx);
        let mut column = column
            .child(Frame::state(cx, phone, self.done(), buttons))
            .children(self.under_way(cx))
            .child(Self::facts(&machine, cx));
        if machine.from_pm() {
            column = column
                .child(Frame::subheading(cx, t!("Apps")))
                .child(self.app_tiles(&machine, apps, cx));
        }
        column
            .child(self.removal(&machine, cx))
            .children(self.services(cx))
            .into_any_element()
    }

    /// What the page says while there is no machine to show.
    fn no_machines(&self, cx: &mut Context<Self>) -> gpui::Div {
        let create = Button::new(t!("Create one"))
            .enabled(self.model.can_create())
            .on_click(cx.listener(|this, _, _, cx| this.open_form(cx)));
        div()
            .flex()
            .flex_col()
            .gap(Measure::space(12.0))
            .children(self.under_way(cx))
            .child(Frame::empty(cx, t!("None yet"), ""))
            .child(div().flex().justify_center().child(create))
    }

    /// Start, or Shut down and Force off, beside the machine's name.
    fn machine_buttons(&self, machine: &Machine, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut buttons = vec![self.power(machine, cx)];
        if machine.state.is_active() {
            let outline = ButtonVariant::Outline;
            buttons.push(self.order(machine, t!("Force off"), Act::ForceOff, outline, cx));
        }
        buttons
    }

    fn removal(&self, machine: &Machine, cx: &mut Context<Self>) -> gpui::Div {
        let destructive = ButtonVariant::Destructive;
        let remove = self.order(machine, t!("Remove"), Act::Remove, destructive, cx);
        div()
            .flex()
            .items_center()
            .gap(Measure::space(12.0))
            .child(Frame::note(cx, remove_note(machine)).flex_1().min_w_0())
            .child(remove)
    }
}
