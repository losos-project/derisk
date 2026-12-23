//! One machine's page: its state, what it is, its apps and removing it.

use derisk_machines::{Act, Confirm, Machine, made_from, removable, remove_note};
use gpui::{AnyElement, Context, FontWeight, IntoElement, ParentElement, Styled, div, px};
use mcsapi_components_gpui::{Button, ButtonVariant, Tokens};

use super::Machines;
use crate::frame::Frame;

impl Machines {
    /// Force off and Remove lose something, so they ask first, in a card at
    /// the top of the page.
    fn confirmation(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let t = Tokens::get(cx);
        let (question, button, act, name) = match self.model.confirm.as_ref()? {
            Confirm::ForceOff(name) => (
                format!("Force {name} off? Whatever it has not saved is lost."),
                "Force off",
                Act::ForceOff,
                name.clone(),
            ),
            Confirm::Remove(name) => (
                format!("Remove {name} and its disk? Its files cannot be brought back."),
                "Remove",
                Act::Remove,
                name.clone(),
            ),
        };
        let confirm = Button::new(button)
            .variant(ButtonVariant::Destructive)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.model.confirm = None;
                let machine = this.model.machines.iter().find(|m| m.name == name).cloned();
                if let Some(machine) = machine {
                    this.model.act(act, &machine);
                }
                cx.notify();
            }));
        let cancel = Button::new("Cancel")
            .variant(ButtonVariant::Outline)
            .on_click(cx.listener(|this, _, _, cx| {
                this.model.confirm = None;
                cx.notify();
            }));
        let body = Frame::body().child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(8.0))
                .child(div().flex_1().child(question))
                .child(cancel)
                .child(confirm),
        );
        Some(Frame::striped_card(cx, t.destructive, body).into_any_element())
    }

    /// The page: a machine, or what to do without one.
    pub(super) fn machine_page(&mut self, phone: bool, cx: &mut Context<Self>) -> AnyElement {
        let column = Frame::column("machines-page").children(self.confirmation(cx));
        let Some(machine) = self.model.shown() else {
            return column
                .child(self.no_machines(phone, cx))
                .children(self.services(cx))
                .into_any_element();
        };
        // Asking a running machine for its apps is an order to the thread.
        let apps = self.model.apps_of(&machine);
        let idle = self.model.busy.is_none();
        let buttons = Self::machine_buttons(&machine, idle, cx);
        let mut column = column
            .child(Frame::header(
                cx,
                phone,
                machine.name.clone(),
                self.model.phase_of(&machine).describe(),
                buttons,
            ))
            .child(Self::facts(&machine, cx));
        if machine.from_pm() {
            column = column
                .child(Frame::subheading(cx, "Apps"))
                .child(Frame::card(cx).child(self.apps_card(&machine, apps, cx)));
        }
        column
            .child(Frame::subheading(cx, "Remove"))
            .child(Frame::card(cx).child(Self::remove_card(&machine, idle, cx)))
            .children(self.services(cx))
            .into_any_element()
    }

    /// What the page says while there is no machine to show.
    fn no_machines(&self, phone: bool, cx: &mut Context<Self>) -> gpui::Div {
        let create = Button::new("Create a machine")
            .enabled(self.model.can_create())
            .on_click(cx.listener(|this, _, _, cx| this.open_form(cx)));
        div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(Frame::header(
                cx,
                phone,
                "Machines",
                "Computers of their own inside this one.",
                Vec::new(),
            ))
            .child(
                Frame::card(cx)
                    .child(Frame::empty(
                        cx,
                        "No machines yet",
                        "A machine is a computer of its own inside this one. Apps you open in \
                         it cannot see your files or other machines' windows.",
                    ))
                    .child(div().flex().justify_center().pb(px(16.0)).child(create)),
            )
    }

    /// Start, or Shut down and Force off, beside the machine's name.
    fn machine_buttons(machine: &Machine, idle: bool, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let target = machine.clone();
        let act = |label: &'static str, act: Act| {
            let target = target.clone();
            Button::new(label)
                .enabled(idle)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.model.act(act, &target);
                    cx.notify();
                }))
                .into_any_element()
        };
        if !machine.state.is_active() {
            return vec![act("Start", Act::Start)];
        }
        let name = machine.name.clone();
        vec![
            act("Shut down", Act::ShutDown),
            Button::new("Force off")
                .variant(ButtonVariant::Outline)
                .enabled(idle)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.model.confirm = Some(Confirm::ForceOff(name.clone()));
                    cx.notify();
                }))
                .into_any_element(),
        ]
    }

    /// What a machine is, with its label down the edge.
    fn facts(machine: &Machine, cx: &Context<Self>) -> gpui::Div {
        let label = div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .child(Frame::dot(Frame::colour(machine.label.rgb()), 12.0))
            .child(machine.label.title())
            .into_any_element();
        let text = |text: String| div().child(text).into_any_element();
        let rows = Frame::rows(
            cx,
            vec![
                ("Label", label),
                ("Made from", text(made_from(machine))),
                ("Memory", text(format!("{} MiB", machine.memory_mib))),
                ("Processors", text(machine.cpus.to_string())),
            ],
        );
        Frame::striped_card(cx, Frame::colour(machine.label.rgb()), rows)
    }

    fn remove_card(machine: &Machine, idle: bool, cx: &mut Context<Self>) -> gpui::Div {
        let name = machine.name.clone();
        let remove = Button::new("Remove")
            .variant(ButtonVariant::Destructive)
            .enabled(idle && removable(machine))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.model.confirm = Some(Confirm::Remove(name.clone()));
                cx.notify();
            }));
        Frame::body().child(
            div()
                .flex()
                .items_center()
                .gap(px(12.0))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(
                            div()
                                .font_weight(FontWeight::MEDIUM)
                                .child(format!("Remove {} and its disk", machine.name)),
                        )
                        .child(Frame::note(cx, remove_note(machine))),
                )
                .child(remove),
        )
    }
}
