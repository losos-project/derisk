//! The menu: what the system or machine shown can be asked for.

use derisk_gpui_kit::frame::Frame;
use derisk_guests::Act;
use derisk_machines::Act as MachineAct;
use gpui::{Action, Context, Div, Menu, MenuItem, prelude::*};
use mcsapi_components_gpui::MenuBar;

use super::Compatibility;
use crate::machines::Ask;

/// Asks the system shown for something.
#[derive(Clone, Debug, PartialEq, Action)]
#[action(namespace = compatibility, no_json)]
struct Order(Act);

impl Compatibility {
    pub(super) fn menus(&self) -> MenuBar {
        if self.machine().is_some() {
            return MenuBar::new([Menu::new("Machine").items([
                Ask::item(self, "Start", MachineAct::Start),
                Ask::item(self, "Shut down", MachineAct::ShutDown),
            ])]);
        }
        let page = self.systems.shown();
        let offers = page.map(Self::offers).unwrap_or_default();
        let items = offers
            .into_iter()
            .map(|offer| MenuItem::action(offer.label, Order(offer.act)).disabled(!offer.enabled));
        let items: Vec<_> = items.collect();
        // A system that can be asked for nothing has no menu.
        let menu = (!items.is_empty()).then(|| Menu::new("System").items(items));
        MenuBar::new(menu)
    }

    /// Has the system shown do `act`.
    pub(super) fn tell(&mut self, act: Act, cx: &mut Context<Self>) {
        if let Some(page) = self.systems.shown_mut() {
            page.act(act);
            cx.notify();
        }
    }

    /// The window's root, which does what the menu says.
    pub(super) fn root(&self, cx: &mut Context<Self>) -> Div {
        Frame::root(cx)
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, Order(act): &Order, _, cx| this.tell(*act, cx)))
            .on_action(cx.listener(|this, Ask(act): &Ask, _, cx| {
                this.machines.ask(*act);
                cx.notify();
            }))
    }
}
