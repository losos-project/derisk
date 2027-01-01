//! Whose rows a group has, and which rows those are.

use derisk_actions::action::Action;
use derisk_plugin::palette::Category;
use mcsapi::WindowId;

use super::{Group, Groups};
use crate::palette::entry::Entry;

/// Whose rows a group has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Owner {
    /// The app with this ID, whose actions they are.
    App(String),
    /// Another system or a virtual machine, whose apps they are.
    System {
        /// Tells it from the others.
        key: String,
        /// The icon theme's name for its picture.
        icon: String,
    },
    /// The desktop itself.
    Desktop(Part),
}

/// What of the desktop's own a group has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// The apps that come with it.
    Apps,
    /// What it does, such as locking the screen and showing a workspace.
    Actions,
    /// What the focused window does.
    Window,
}

impl Part {
    /// How many of its rows are few enough to list on their own.
    pub(super) const FEW: usize = 3;

    /// The group of it.
    #[must_use]
    pub fn group(self) -> Group {
        let name = match self {
            Self::Apps => "System apps",
            Self::Actions => "System actions",
            Self::Window => "Window",
        };
        Group {
            of: Owner::Desktop(self),
            name: name.to_owned(),
        }
    }

    const fn key(self) -> &'static str {
        match self {
            Self::Apps => "group:desktop:apps",
            Self::Actions => "group:desktop:actions",
            Self::Window => "group:desktop:window",
        }
    }
}

impl Owner {
    /// Tells its group's row from the others.
    pub(super) fn key(&self) -> String {
        match self {
            Self::App(id) => format!("group:app:{id}"),
            Self::System { key, .. } => format!("group:system:{key}"),
            Self::Desktop(part) => part.key().to_owned(),
        }
    }

    /// The icon theme's name for its picture. An app has its own.
    #[must_use]
    pub fn icon(&self) -> Option<&str> {
        match self {
            Self::App(_) => None,
            Self::System { icon, .. } => Some(icon),
            Self::Desktop(Part::Apps) => Some("applications-other"),
            Self::Desktop(Part::Actions) => Some("preferences-desktop"),
            Self::Desktop(Part::Window) => Some("preferences-system-windows"),
        }
    }
}

/// Which group an entry is in, without a copy of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Member<'a> {
    Action(&'a str),
    App(&'a Group),
    Desktop(Part),
}

impl<'a> Member<'a> {
    /// Where the entries of `group` are.
    pub(super) const fn of(group: &'a Group) -> Self {
        match &group.of {
            Owner::App(id) => Self::Action(id.as_str()),
            Owner::System { .. } | Owner::Desktop(Part::Apps) => Self::App(group),
            Owner::Desktop(part) => Self::Desktop(*part),
        }
    }

    /// Whether so few rows as `count` are listed rather than their group.
    pub(super) const fn lists(self, count: usize) -> bool {
        match self {
            Self::App(group) if !matches!(group.of, Owner::Desktop(_)) => count < 2,
            Self::Action(_) => count < 2,
            Self::App(_) | Self::Desktop(_) => count <= Part::FEW,
        }
    }
}

impl Groups {
    pub(super) fn member<'a>(&'a self, entry: &'a Entry) -> Option<Member<'a>> {
        let app = |key: &str| self.0.get(key).map(Member::App);
        match (entry.category, entry.actions.first()?) {
            (Category::App, Action::Launch { app: id }) => app(id),
            (Category::AppAction, Action::LaunchAction { app, .. }) => Some(Member::Action(app)),
            (_, Action::PaletteCommand { source, command }) => match source.as_str() {
                "machines" => app(&Self::machine(command["machine"].as_str()?)),
                "power" => Some(Member::Desktop(Part::Actions)),
                _ => None,
            },
            (Category::AppCommand, Action::Focus { .. }) => self.of_menus(entry).map(Member::of),
            (Category::AppCommand, _)
            | (
                Category::Command,
                Action::ToggleMaximize { .. }
                | Action::Minimize { .. }
                | Action::KeepOnTop { .. }
                | Action::Promote
                | Action::Close { .. }
                | Action::Float { .. }
                | Action::Tile { .. }
                | Action::Snap { .. },
            ) => Some(Member::Desktop(Part::Window)),
            (Category::Command | Category::Workspace | Category::Session | Category::System, _) => {
                Some(Member::Desktop(Part::Actions))
            }
            _ => None,
        }
    }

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
        self.0.retain(|key, _| !key.starts_with(Self::WINDOW));
        let windows = windows.into_iter();
        self.0
            .extend(windows.map(|(window, group)| (Self::window(window.get()), group)));
    }

    /// Begins a window's key.
    const WINDOW: &str = "window:";

    /// What a window's menus are found by, in place of an app's ID.
    fn window(window: u64) -> String {
        format!("{}{window}", Self::WINDOW)
    }

    /// Has the rows of each of these virtual machines, and of no other, in
    /// a group of the machine's name.
    pub fn set_machines<'a>(&mut self, names: impl Iterator<Item = &'a str>) {
        self.0.retain(|key, _| !key.starts_with(Self::MACHINE));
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
    const MACHINE: &str = "machine:";

    /// What a machine's rows are found by, in place of an app's ID.
    fn machine(name: &str) -> String {
        format!("{}{name}", Self::MACHINE)
    }
}
