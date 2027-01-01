//! The open apps' menus, item by item, as the palette's plugins see them.

use derisk_actions::{
    action::Action,
    menu::{self, MenuEntry},
};
use derisk_plugin::palette::MenuCommand;
use mcsapi::WindowId;

use super::{Group, Owner};
use crate::shell::Shell;

/// The commands in the menus of one window.
pub(super) struct Commands<'a> {
    shell: &'a Shell,
    window: WindowId,
    /// Its app's name.
    app: String,
    found: Vec<MenuCommand>,
}

impl<'a> Commands<'a> {
    /// The focused window's, then those of every app's window.
    ///
    /// An app's are all that the top bar shows for the window of it that was
    /// used last. They go to that window first, by which
    /// [`Groups`](super::Groups) lists them in the app's own row only.
    pub(super) fn of(shell: &'a Shell) -> Vec<MenuCommand> {
        let focused = shell.focused().into_iter().map(|window| {
            let mut commands = Self::in_window(shell, window);
            for own in shell.menus.app_menus(window.get()) {
                commands.add(&own.entries, &own.title, &[]);
            }
            let shells = menu::window_menu();
            commands.add(&shells.entries, &shells.title, &[]);
            commands.found
        });
        let apps = shell.apps_windows().into_iter().map(|window| {
            let mut commands = Self::in_window(shell, window);
            let first = [Action::Focus {
                window: window.get(),
            }];
            for shown in shell.menus.bar(Some(window.get())) {
                commands.add(&shown.entries, &shown.title, &first);
            }
            commands.found
        });
        focused.chain(apps).flatten().collect()
    }

    fn in_window(shell: &'a Shell, window: WindowId) -> Self {
        Self {
            shell,
            window,
            app: shell.app_name(window),
            found: Vec::new(),
        }
    }

    /// Adds every enabled item of the menu at `path`, such as "File" or
    /// "File › Export", each of which does `first` before anything else.
    fn add(&mut self, entries: &[MenuEntry], path: &str, first: &[Action]) {
        for entry in entries {
            match entry {
                MenuEntry::Item {
                    id,
                    label,
                    shortcut,
                    enabled: true,
                    ..
                } => {
                    let Some(action) = self.action(id) else {
                        continue;
                    };
                    let actions = first.iter().chain([&action]);
                    let actions = actions.map(serde_json::to_string);
                    self.found.push(MenuCommand {
                        label: label.clone(),
                        path: format!("{path} › {label}"),
                        app: self.app.clone(),
                        shortcut: shortcut.clone(),
                        shell: first.is_empty() && Self::is_shells(id),
                        actions: actions.map(Result::unwrap_or_default).collect(),
                    });
                }
                MenuEntry::Submenu { label, entries } => {
                    self.add(entries, &format!("{path} › {label}"), first);
                }
                MenuEntry::Item { .. } | MenuEntry::Separator => {}
            }
        }
    }

    /// Whether the item `id` is the shell's own, and no app's.
    fn is_shells(id: &str) -> bool {
        id.starts_with(menu::SHELL_PREFIX)
    }

    /// What picking the item `id` does. Keeping a window on top is refused
    /// for an untrusted machine's, so the palette does not offer it.
    fn action(&self, id: &str) -> Option<Action> {
        let window = self.window.get();
        if !Self::is_shells(id) {
            return Some(Action::ActivateMenu {
                window: Some(window),
                item: id.to_owned(),
            });
        }
        let untrusted = self.shell.is_untrusted(self.window);
        menu::shell_action(id, window)
            .filter(|action| !(untrusted && matches!(action, Action::KeepOnTop { .. })))
    }
}

impl Shell {
    /// What `window`'s app is called.
    fn app_name(&self, window: WindowId) -> String {
        let (app, _) = self.window_label(window).unwrap_or_default();
        self.apps.look(app).name.into_owned()
    }

    /// The window of each app that was used last, the latest first.
    fn apps_windows(&self) -> Vec<WindowId> {
        let mut names = Vec::new();
        let windows = self.last_used().filter(|window| {
            let name = self.app_name(*window);
            let new = !names.contains(&name);
            names.extend(new.then_some(name));
            new
        });
        windows.collect()
    }

    /// Each of those windows and the row its menus' items are listed in,
    /// which has the desktop actions of the app among `apps` that it is of.
    pub(crate) fn apps_menus(&self, apps: &[super::App]) -> Vec<(WindowId, Group)> {
        let windows = self.apps_windows().into_iter();
        let groups = windows.map(|window| {
            let name = self.app_name(window);
            let app = apps.iter().find(|app| app.name == name);
            let id = app.map_or_else(|| name.clone(), |app| app.id.clone());
            let of = Owner::App(id);
            (window, Group { of, name })
        });
        groups.collect()
    }
}
