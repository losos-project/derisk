//! The apps the palette offers, core and installed.

use std::{path::PathBuf, sync::mpsc};

use derisk_desktop::desktop::{self, DesktopEntry};
use derisk_guests::Guest;
use derisk_shell::palette;

use super::session::Session;

/// What the palette's file index sends back: files under home. Installed
/// applications come back on their own channel, so a new app does not wait
/// for the file walk.
pub(super) type Index = Vec<palette::File>;

/// The core apps' own `.desktop` files, of those this computer lists.
pub(super) fn core_desktop_entries() -> Vec<DesktopEntry> {
    derisk_apps::AppInfo::listed().collect()
}

/// Installed applications except hidden ones and copies of the core apps.
pub(super) fn installed_apps() -> Vec<DesktopEntry> {
    desktop::scan(&desktop::application_dirs())
        .into_iter()
        .filter(listed)
        .collect()
}

/// Whether an installed app belongs in the palette and the app index: not
/// hidden from menus, and not a copy of a core app. The systems had an app
/// each before Compatibility, whose Flatpaks may still be there.
fn listed(entry: &DesktopEntry) -> bool {
    let systems = || {
        Guest::ALL
            .iter()
            .any(|guest| entry.id.strip_suffix(".desktop") == Some(guest.id()))
    };
    !entry.no_display && derisk_apps::find(&entry.id).is_none() && !systems()
}

/// The core apps and installed apps, with their desktop actions, for the
/// palette's apps plugin.
///
/// The Machines app is among them only when the person asked to see the
/// machines (`machines.show`).
pub(super) fn palette_apps(
    core: &[DesktopEntry],
    installed: &[DesktopEntry],
    show_machines: bool,
) -> Vec<palette::App> {
    let core = core
        .iter()
        .filter(|e| {
            show_machines
                || derisk_apps::find(&e.id).is_none_or(|app| app.id != derisk_apps::MACHINES)
        })
        .map(|e| {
            let icon = derisk_apps::find(&e.id).map_or("🖥", |app| app.icon);
            palette::desktop_app(e, icon)
        });
    let installed = installed.iter().map(|e| palette::desktop_app(e, "🖥"));
    core.chain(installed).collect()
}

/// The groups the palette lists the core apps and those of other systems in.
pub(super) fn palette_groups(core: &[DesktopEntry], installed: &[DesktopEntry]) -> palette::Groups {
    let core = core
        .iter()
        .map(|entry| (entry.id.clone(), palette::Part::Apps.group()));
    let grouped = installed.iter().filter_map(|entry| {
        let program = entry.argv().into_iter().next()?;
        let system = Guest::opened_by(&program)?;
        let group = palette::Group {
            of: palette::Owner::System {
                key: system.key().to_owned(),
                icon: system.icon().to_owned(),
            },
            name: system.name().to_owned(),
        };
        Some((entry.id.clone(), group))
    });
    core.chain(grouped).collect()
}

/// Names and icons for app IDs: the core apps (with their emoji for a
/// theme without their icon), then installed apps.
pub(super) fn app_index(
    core: &[DesktopEntry],
    installed: &[DesktopEntry],
) -> derisk_desktop::apps::Apps {
    let core = core.iter().map(|e| {
        let glyph = derisk_apps::find(&e.id).map_or("", |app| app.icon);
        (e, glyph)
    });
    derisk_desktop::apps::Apps::new(core.chain(installed.iter().map(|e| (e, ""))))
}

impl Session {
    /// The installed apps as `list_apps` tells them: name and the ID to
    /// open each by, derisk's own first.
    pub(crate) fn app_list(&self) -> String {
        self.core_apps
            .iter()
            .chain(&self.installed)
            .map(|e| format!("{} ({})", e.name, e.id))
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// The installed app a desktop file ID names. One installed since the
    /// apps were last read (the palette reads them again only as it opens)
    /// is not among them, and its ID would run as a command that does not
    /// exist: so on a miss they are read again, which takes a few
    /// milliseconds, and the palette and the app index learn of it too.
    /// Apps hidden from menus are found as well, since asking for one by
    /// its ID is how they are meant to start.
    pub(super) fn installed_entry(&mut self, app: &str) -> Option<DesktopEntry> {
        if let Some(entry) = self.installed.iter().find(|e| e.id == app) {
            return Some(entry.clone());
        }
        // A plain command is no desktop file ID; reading every application
        // directory for it would find nothing.
        if !app.ends_with(".desktop") {
            return None;
        }
        let all = desktop::scan(&desktop::application_dirs());
        let found = all.iter().find(|e| e.id == app).cloned();
        let installed: Vec<DesktopEntry> = all.into_iter().filter(listed).collect();
        if installed != self.installed {
            self.take_installed(installed);
        }
        found
    }

    /// Lists the apps that are installed now.
    fn take_installed(&mut self, installed: Vec<DesktopEntry>) {
        let machines = self.settings.current().machines.show;
        self.ui.palette.apps = palette_apps(&self.core_apps, &installed, machines);
        self.ui.palette.groups = palette_groups(&self.core_apps, &installed);
        self.group_machines();
        self.shell.apps = app_index(&self.core_apps, &installed);
        self.installed = installed;
    }

    /// Re-indexes home on a background thread each time the palette opens,
    /// so file results stay fresh without stalling a frame, and reads the
    /// power modes the same way.
    pub(super) fn palette_opened(&mut self) {
        let open = self.shell.palette_visible();
        if open && !self.palette.open {
            self.power_modes.start(None);
            // Refresh the app list on its own thread, so a freshly installed
            // Android app (whose desktop entry lands in ~/.local/share/
            // applications after the session started) is picked up without
            // waiting for the file index to finish.
            let (txi, rxi) = mpsc::channel();
            std::thread::spawn(move || {
                let _ = txi.send(installed_apps());
            });
            self.installed_rx = Some(rxi);
            let (tx, rx) = mpsc::channel();
            std::thread::spawn(move || {
                let home = std::env::var_os("HOME").map(PathBuf::from);
                let files = home
                    .as_deref()
                    .map(|home| palette::index_files(home, 4, 20_000))
                    .unwrap_or_default()
                    .iter()
                    .map(|path| palette::file(path, home.as_deref()))
                    .collect::<Vec<_>>();
                let _ = tx.send(files);
            });
            self.index = Some(rx);
        }
        self.palette.open = open;
        if let Some(installed) = self.installed_rx.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.take_installed(installed);
            self.installed_rx = None;
        }
        if let Some(files) = self.index.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.ui.palette.set_files(files);
            self.index = None;
        }
        self.poll_power_modes();
    }
}
