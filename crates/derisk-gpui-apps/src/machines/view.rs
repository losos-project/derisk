//! What the Machines app and Compatibility both draw of a machine: its place
//! in the list, its state, what it is and its apps.

use derisk_machines::{Act, Apps, Machine, MachinesModel, Phase, made_from};
use derisk_words::t;
use gpui::{
    AnyElement, Context, IntoElement, ParentElement, SharedString, Stateful,
    StatefulInteractiveElement as _, Styled, div,
};
use mcsapi_components_gpui::{Button, ButtonVariant, Measure, Spinner, Tokens};

use derisk_gpui_kit::{Sidebar, frame::Frame};

/// A window that shows machines.
pub(crate) trait MachineView: Sized + 'static {
    /// The machines and the orders to them.
    fn model(&self) -> &MachinesModel;

    /// [`MachineView::model`], to act on.
    fn model_mut(&mut self) -> &mut MachinesModel;

    /// What lists them.
    fn machines_sidebar(&self) -> &Sidebar;

    /// `machine` in the list, in its label's colour, with how far it is.
    fn machine_entry(
        &self,
        machine: &Machine,
        open: bool,
        cx: &Context<Self>,
    ) -> Stateful<gpui::Div> {
        let id = SharedString::from(format!("machine-{}", machine.name));
        self.machines_sidebar()
            .item(cx, id, &machine.name, open)
            .child(Frame::dot(Frame::colour(machine.label.rgb()), 10.0))
            .child(div().flex_1().min_w_0().child(machine.name.clone()))
            .child(self.phase(machine, cx))
    }

    /// The word for how far `machine` is, quiet unless it is on its way or
    /// something is wrong.
    fn phase(&self, machine: &Machine, cx: &Context<Self>) -> gpui::Div {
        let t = Tokens::get(cx);
        let phase = self.model().phase_of(machine);
        let colour = match phase {
            Phase::Failed => t.destructive,
            Phase::Starting => t.primary,
            _ => t.foreground,
        };
        div()
            .flex_none()
            .text_size(Measure::text(12.0))
            .text_color(colour)
            .child(phase.describe())
    }

    /// Start or Shut down, beside the machine's name.
    fn power(&self, machine: &Machine, cx: &mut Context<Self>) -> AnyElement {
        let (label, act) = if machine.state.is_active() {
            (t!("Shut down"), Act::ShutDown)
        } else {
            (t!("Start"), Act::Start)
        };
        self.order(machine, label, act, ButtonVariant::Default, cx)
    }

    /// The button `label` that asks for `act` of `machine`, the one shown.
    fn order(
        &self,
        machine: &Machine,
        label: &'static str,
        act: Act,
        variant: ButtonVariant,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        Button::new(label)
            .variant(variant)
            .enabled(self.model().can(act, machine))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.model_mut().ask(act);
                cx.notify();
            }))
            .into_any_element()
    }

    /// What the machines are doing, in words with their program's latest
    /// line, or why they could not do what was asked.
    fn under_way(&self, cx: &mut Context<Self>) -> Option<gpui::Div> {
        let model = self.model();
        if let Some(busy) = &model.busy {
            // The line shows that a slow step moves.
            let line = model.log.last();
            let line = line.map(|line| Frame::note(cx, line.clone()).into_any_element());
            let line = line.into_iter().collect();
            return Some(Frame::working(busy.clone(), line, Vec::new()));
        }
        let why = model.status.as_ref()?.as_ref().err()?.clone();
        let dismiss = Button::new(t!("Dismiss"))
            .variant(ButtonVariant::Ghost)
            .on_click(cx.listener(|this, _, _, cx| {
                this.model_mut().status = None;
                cx.notify();
            }));
        Some(Frame::failed(cx, why, vec![dismiss.into_any_element()]))
    }

    /// What the last order did. How far a machine is stands in the list.
    fn done(&self) -> String {
        let status = self.model().status.clone();
        status.and_then(Result::ok).unwrap_or_default()
    }

    /// What a machine is.
    fn facts(machine: &Machine, cx: &Context<Self>) -> gpui::Div {
        let label = div()
            .flex()
            .items_center()
            .gap(Measure::space(8.0))
            .child(Frame::dot(Frame::colour(machine.label.rgb()), 12.0))
            .child(machine.label.title())
            .into_any_element();
        let text = |text: String| div().child(text).into_any_element();
        Frame::rows(
            cx,
            vec![
                (t!("Label"), label),
                (t!("Made from"), text(made_from(machine))),
                (
                    t!("Memory"),
                    text(t!("%{memory_mib} MiB", memory_mib = machine.memory_mib)),
                ),
                (t!("Processors"), text(machine.cpus.to_string())),
            ],
        )
    }

    /// The apps `machine` can open, as icons that open them on the desktop.
    fn app_tiles(&self, machine: &Machine, apps: Apps, cx: &mut Context<Self>) -> gpui::Div {
        let idle = self.model().busy.is_none();
        match apps {
            Apps::NotRunning => {
                let note = t!(
                    "Start %{name} to open its apps from here.",
                    name = machine.name
                );
                Frame::note(cx, note)
            }
            Apps::Asking => {
                let what = if self.model().phase_of(machine) == Phase::Starting {
                    t!("%{name} is starting", name = machine.name)
                } else {
                    t!("Asking %{name} which apps it has", name = machine.name)
                };
                div()
                    .flex()
                    .items_center()
                    .gap(Measure::space(8.0))
                    .child(Spinner::new())
                    .child(Frame::note(cx, what))
            }
            Apps::Password => Self::password(machine, cx),
            Apps::Empty => Frame::note(cx, t!("It has no apps to show here.")),
            Apps::Some(apps) => {
                let tiles = apps.into_iter().enumerate().map(|(index, app)| {
                    let icon = derisk_icons::find(&app.id, 48);
                    let machine = machine.name.clone();
                    Frame::tile(cx, ("guest-app", index), &app.name, icon)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if idle {
                                this.model_mut().open_app(&machine, app.clone());
                                cx.notify();
                            }
                        }))
                        .into_any_element()
                });
                let gap = Measure::space(8.0);
                div().flex().flex_wrap().gap(gap).children(tiles)
            }
        }
    }

    /// Why the apps are not shown, which opens to the button that asks for a
    /// password and then for them.
    fn password(machine: &Machine, cx: &mut Context<Self>) -> gpui::Div {
        let name = machine.name.clone();
        let show = Button::new(t!("Show its apps"))
            .variant(ButtonVariant::Outline)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.model_mut().list_apps(&name);
                cx.notify();
            }));
        let why = t!("Seeing its apps takes an administrator's password.");
        div().child(Frame::actions(
            format!("apps-{}", machine.name),
            why,
            [show],
        ))
    }
}
