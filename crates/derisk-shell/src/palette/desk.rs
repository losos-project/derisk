//! The desktop as the palette's plugins see it.

use derisk_plugin::palette::{
    App, Desk, MenuCommand, Registration, TrayItem, View, Window, Workspace,
};

use derisk_nearest::Nearest;
use derisk_words::t;

use crate::shell::Shell;
use derisk_actions::{
    action::Action,
    menu::{self, MenuEntry},
};

/// The desktop as the palette's plugins see it, without the files, which
/// [`Catalog`](super::Catalog) adds only for a plugin that reads them, and without what the
/// file index found for the typed text, which the caller adds once it has
/// answered.
#[must_use]
pub fn view(shell: &Shell, apps: &[App]) -> View {
    let focused = shell.focused();
    let mut windows = Vec::new();
    let mut desk = Desk {
        workspaces: Vec::new(),
        window_focused: focused.is_some(),
        can_add_workspace: shell.can_add_workspace(),
    };
    let active = shell.active_workspace();
    for (number, &ws) in (1_u32..).zip(shell.workspaces()) {
        let on = shell.windows_on(ws);
        desk.workspaces.push(Workspace {
            number,
            windows: on.len().nearest(),
            active: u64::from(number) == active,
        });
        for w in on {
            let (app, title) = shell.window_label(w).unwrap_or_default();
            windows.push(Window {
                id: w.get(),
                app: shell.apps.look(app).name.into_owned(),
                title: title.to_owned(),
                workspace: number,
                minimized: shell.is_minimized(w),
                focused: Some(w) == focused,
            });
        }
    }

    // The focused app's own menus, then the shell's Window menu.
    let mut menus = Vec::new();
    if let Some(w) = focused {
        let window = Some(w.get());
        let (app, _) = shell.window_label(w).unwrap_or_default();
        let app = shell.apps.look(app).name.into_owned();
        let command =
            |path: &str, shortcut: Option<&str>, shell: bool, action: Action| MenuCommand {
                label: path.rsplit(" › ").next().unwrap_or(path).to_owned(),
                path: path.to_owned(),
                app: app.clone(),
                shortcut: shortcut.map(str::to_owned),
                shell,
                actions: vec![serde_json::to_string(&action).unwrap_or_default()],
            };
        for m in shell.menus.app_menus(w.get()) {
            flatten(&m.entries, &m.title, &mut |id, path, shortcut| {
                let action = Action::ActivateMenu {
                    window,
                    item: id.to_owned(),
                };
                menus.push(command(path, shortcut, false, action));
            });
        }
        let window_menu = menu::window_menu();
        // Keeping a window on top is refused for an untrusted machine's, so
        // the palette does not offer it.
        let untrusted = shell.is_untrusted(w);
        flatten(
            &window_menu.entries,
            t!("Window"),
            &mut |id, path, shortcut| {
                if untrusted
                    && matches!(
                        menu::shell_action(id, w.get()),
                        Some(Action::KeepOnTop { .. })
                    )
                {
                    return;
                }
                if let Some(action) = menu::shell_action(id, w.get()) {
                    menus.push(command(path, shortcut, true, action));
                }
            },
        );
    }

    View {
        hour: shell.clock.hour,
        apps: apps.to_vec(),
        suggested: shell.habits.suggestions(shell.clock.hour, 5),
        windows,
        menus,
        desk,
        tray: shell
            .tray
            .items()
            // One that only has a menu does nothing when it is chosen.
            .filter(|item| !item.opens_menu)
            .map(|item| TrayItem {
                id: item.id.clone(),
                title: item.title.clone(),
            })
            .collect(),
        failed_units: shell.failed_units.clone(),
        files: Vec::new(),
        file_matches: Vec::new(),
        search_engine: shell.effects.search.map(|e| e.name().to_owned()),
        registered: shell
            .palette_sources
            .iter()
            .map(|(source, data)| Registration {
                source: source.to_owned(),
                data: data.to_string(),
            })
            .collect(),
    }
}

/// Visits every enabled menu item as `(id, "Menu › Submenu › Item", shortcut)`.
fn flatten(entries: &[MenuEntry], path: &str, visit: &mut dyn FnMut(&str, &str, Option<&str>)) {
    for entry in entries {
        match entry {
            MenuEntry::Item {
                id,
                label,
                shortcut,
                enabled: true,
                ..
            } => visit(id, &format!("{path} › {label}"), shortcut.as_deref()),
            MenuEntry::Submenu { label, entries } => {
                flatten(entries, &format!("{path} › {label}"), visit);
            }
            MenuEntry::Item { .. } | MenuEntry::Separator => {}
        }
    }
}
