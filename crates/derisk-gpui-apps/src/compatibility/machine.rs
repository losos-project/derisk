//! The page of a virtual machine the person made.

use derisk_machines::{Machine, MachinesModel};
use derisk_words::t;
use gpui::{
    AnyElement, Context, InteractiveElement as _, IntoElement, MouseButton, ParentElement,
    StatefulInteractiveElement as _,
};

use super::Compatibility;
use crate::machines::MachineView;
use derisk_gpui_kit::{Sidebar, frame::Frame};

impl MachineView for Compatibility {
    fn model(&self) -> &MachinesModel {
        &self.machines
    }

    fn model_mut(&mut self) -> &mut MachinesModel {
        &mut self.machines
    }

    fn machines_sidebar(&self) -> &Sidebar {
        &self.sidebar
    }
}

impl Compatibility {
    /// The machine whose page is shown: the one picked, or the first when
    /// this computer has no other system.
    pub(super) fn machine(&self) -> Option<Machine> {
        let picked = self.machines.selected.is_some() || self.systems.shown().is_none();
        let shown = self.machines.shown();
        shown.filter(|_| self.machines.show && picked)
    }

    fn choose_machine(&mut self, name: &str, cx: &mut Context<Self>) {
        self.machines.selected = Some(name.to_owned());
        self.machines.status = None;
        cx.notify();
    }

    /// The machines in the list, once the person asked to see them.
    pub(super) fn machine_entries(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        if !self.machines.show {
            return Vec::new();
        }
        let shown = self.machine().map(|machine| machine.name);
        let entries = self.machines.machines.iter().map(|machine| {
            let name = machine.name.clone();
            let open = shown.as_ref() == Some(&name);
            let clicked = name.clone();
            self.machine_entry(machine, open, cx)
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |this, _, _, cx| this.choose_machine(&clicked, cx)),
                )
                .on_click(cx.listener(move |this, _, _, cx| this.choose_machine(&name, cx)))
                .into_any_element()
        });
        entries.collect()
    }

    /// `machine`'s state with Start or Shut down beside it, what it is and
    /// its apps. The Machines app makes, changes and removes them.
    pub(super) fn machine_page(
        &mut self,
        machine: &Machine,
        phone: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        // Asking a running machine for its apps is an order to the thread.
        let apps = self.machines.apps_of(machine);
        let buttons = vec![self.power(machine, cx)];
        let mut column = Frame::column("machine")
            .child(Frame::state(cx, phone, self.done(), buttons))
            .children(self.under_way(cx))
            .child(Self::facts(machine, cx));
        if machine.from_pm() {
            let tiles = self.app_tiles(machine, apps, cx);
            column = column.child(Frame::subheading(cx, t!("Apps"))).child(tiles);
        }
        column.into_any_element()
    }
}
