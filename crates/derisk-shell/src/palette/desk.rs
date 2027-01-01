//! The desktop as the palette's plugins see it.

use derisk_plugin::palette::{App, Desk, Registration, TrayItem, View, Window, Workspace};

use derisk_nearest::Nearest;

use super::commands::Commands;
use crate::shell::Shell;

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

    View {
        hour: shell.clock.hour,
        apps: apps.to_vec(),
        suggested: shell.habits.suggestions(shell.clock.hour, 5),
        windows,
        menus: Commands::of(shell),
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
