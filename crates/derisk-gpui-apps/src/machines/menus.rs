//! The Machines app's menu, and what its items do. Compatibility has the
//! same items for a machine it shows.

use derisk_gpui_kit::{frame::Frame, menus::Menus};
use derisk_machines::Act;
use gpui::{Action, App, Context, Div, KeyBinding, Menu, MenuItem, actions, prelude::*};
use mcsapi_components_gpui::MenuBar;

use super::{MachineView, Machines};

actions!(
    machines,
    [
        /// Opens the form for a new machine.
        NewMachine,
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
        let machine = Menu::new("Machine").items([
            MenuItem::action("New machine", NewMachine).disabled(!self.can_create()),
            MenuItem::separator(),
            Ask::item(self, "Start", Act::Start),
            Ask::item(self, "Shut down", Act::ShutDown),
            Ask::item(self, "Force off", Act::ForceOff),
            MenuItem::separator(),
            Ask::item(self, "Remove", Act::Remove),
        ]);
        MenuBar::new([machine])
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
            .on_action(cx.listener(|this, Ask(act): &Ask, _, cx| {
                this.model.ask(*act);
                cx.notify();
            }))
    }
}
