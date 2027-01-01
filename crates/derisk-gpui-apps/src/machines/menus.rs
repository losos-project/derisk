//! The Machines app's menu, and what its items do. Compatibility has the
//! same items for a machine it shows.

use derisk_gpui_kit::{RightClick, RightClicked, frame::Frame, menus::Menus};
use derisk_machines::{Act, Machine};
use derisk_words::t;
use gpui::{Action, App, Context, Div, KeyBinding, actions, prelude::*};
use mcsapi_components_gpui::{Menu, MenuBar, MenuItem};

use super::{MachineView, Machines};

actions!(
    machines,
    [
        /// Opens the form for a new machine.
        NewMachine,
        /// Has apps from the desktop open in the machine shown, or not.
        OpenAppsHere,
    ]
);

/// Asks the machine shown for something.
#[derive(Clone, Debug, PartialEq, Action)]
#[action(namespace = machines, no_json)]
pub(crate) struct Ask(pub(crate) Act);

impl Ask {
    /// The item `name` that asks the machine `view` shows for `act`.
    pub(crate) fn item(view: &impl MachineView, name: &'static str, act: Act) -> MenuItem {
        let model = view.model();
        let can = model.confirm.is_none()
            && model.form.is_none()
            && model
                .shown()
                .is_some_and(|machine| model.can(act, &machine));
        MenuItem::action(name, Self(act)).disabled(!can)
    }
}

impl Machines {
    pub(super) fn bind_keys(cx: &mut App) {
        let new = KeyBinding::new("ctrl-n", NewMachine, Some("Machines"));
        Menus::bind_keys(cx, [new]);
    }

    fn can_create(&self) -> bool {
        self.model.can_create() && self.model.form.is_none()
    }

    pub(super) fn menus(&self) -> MenuBar {
        let items = self.sidebar.menu(self.items());
        MenuBar::new([Menu::new(t!("Control")).items(items)])
    }

    /// What can be asked for now, from the menu and a right click.
    pub(super) fn items(&self) -> Vec<MenuItem> {
        let idle = self.model.confirm.is_none() && self.model.form.is_none();
        let target = self.model.shown().filter(Machine::from_pm);
        let here = target
            .as_ref()
            .is_some_and(|machine| self.model.open_apps_in == machine.name);
        vec![
            MenuItem::action(t!("New machine"), NewMachine).disabled(!self.can_create()),
            MenuItem::separator(),
            Ask::item(self, t!("Start"), Act::Start),
            Ask::item(self, t!("Shut down"), Act::ShutDown),
            Ask::item(self, t!("Force off"), Act::ForceOff),
            MenuItem::separator(),
            MenuItem::action(t!("Open apps from the desktop here"), OpenAppsHere)
                .switch(here)
                .disabled(!idle || target.is_none()),
            MenuItem::separator(),
            Ask::item(self, t!("Remove"), Act::Remove),
        ]
    }

    /// The window's root, which does what the menu and its key say.
    pub(super) fn root(&self, cx: &mut Context<Self>) -> Div {
        Frame::root(cx)
            .key_context("Machines")
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &NewMachine, _, cx| {
                if this.can_create() {
                    this.open_form(cx);
                }
            }))
            .on_action(cx.listener(|this, _: &OpenAppsHere, _, cx| {
                if let Some(machine) = this.model.shown() {
                    let here = this.model.open_apps_in == machine.name;
                    this.model.set_open_apps_in(&machine, !here);
                    cx.notify();
                }
            }))
            .on_action(cx.listener(|this, Ask(act): &Ask, _, cx| {
                this.model.ask(*act);
                cx.notify();
            }))
    }
}

impl RightClicked for Machines {
    fn right_click(&mut self) -> &mut RightClick {
        &mut self.right_click
    }

    fn right_click_items(&mut self, _: &App) -> Vec<MenuItem> {
        self.items()
    }
}
