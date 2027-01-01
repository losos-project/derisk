//! The groups of what is running: open apps' menus, and virtual machines.

use derisk_actions::action::Action;
use mcsapi::WindowId;

use super::{Group, Groups, Owner};
use crate::palette::entry::Entry;

impl Groups {
    /// The row with what the menus of the app hold that `entry` is an item
    /// of.
    pub(super) fn of_menus(&self, entry: &Entry) -> Option<&Group> {
        let (Action::Focus { window }
        | Action::ActivateMenu {
            window: Some(window),
            ..
        }) = entry.actions.first()?
        else {
            return None;
        };
        self.0.get(&Self::window(*window))
    }

    /// Has what the menus of each of these windows hold, and of no other, in
    /// the row of its app's actions.
    pub(crate) fn set_windows(&mut self, windows: Vec<(WindowId, Group)>) {
        self.0.retain(|key, _| !key.starts_with(Self::window_key()));
        let windows = windows.into_iter();
        self.0
            .extend(windows.map(|(window, group)| (Self::window(window.get()), group)));
    }

    /// Begins a window's key.
    const fn window_key() -> &'static str {
        "window:"
    }

    /// What a window's menus are found by, in place of an app's ID.
    fn window(window: u64) -> String {
        format!("{}{window}", Self::window_key())
    }

    /// Has the rows of each of these virtual machines, and of no other, in
    /// a group of the machine's name.
    pub fn set_machines<'a>(&mut self, names: impl Iterator<Item = &'a str>) {
        self.0
            .retain(|key, _| !key.starts_with(Self::machine_key()));
        self.0.extend(names.map(|name| {
            let group = Group {
                of: Owner::System {
                    key: Self::machine(name),
                    icon: "computer".to_owned(),
                },
                name: name.to_owned(),
            };
            (Self::machine(name), group)
        }));
    }

    /// Begins a machine's key. No app's ID has a colon.
    const fn machine_key() -> &'static str {
        "machine:"
    }

    /// What a machine's rows are found by, in place of an app's ID.
    pub(super) fn machine(name: &str) -> String {
        format!("{}{name}", Self::machine_key())
    }
}
