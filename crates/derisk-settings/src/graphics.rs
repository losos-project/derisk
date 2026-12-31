//! The Graphics card page's apps, of every kind, and which may use it.

use crate::{
    SettingsApp,
    flatpak::{App, Key},
};
use derisk_apps::AppInfo;
use derisk_desktop::desktop::{self, DesktopEntry};
use derisk_guests::Guest;

/// An app the page has a switch for.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GraphicsApp {
    /// The app's ID. Android's, Windows' and macOS's stand for all of
    /// theirs, which draw in one machine.
    pub id: String,
    /// Its name.
    pub name: String,
}

impl GraphicsApp {
    /// derisk's own apps, the Flatpak ones, the others of `installed` and
    /// `systems`.
    fn all(installed: Vec<DesktopEntry>, flatpaks: &[App], systems: &[Guest]) -> Vec<Self> {
        let others = installed.into_iter().filter(|entry| {
            let opener = entry.argv().into_iter().next().unwrap_or_default();
            !entry.no_display
                && derisk_apps::find(&entry.id).is_none()
                && Guest::opened_by(&opener).is_none()
        });
        let entries = AppInfo::listed().chain(others).map(|entry| Self {
            id: entry.id.trim_end_matches(".desktop").to_owned(),
            name: entry.name,
        });
        // Flatpak names what an app brings after the app.
        let entries = entries.filter(|entry| {
            !flatpaks.iter().any(|app| {
                let rest = entry.id.strip_prefix(&app.id);
                rest.is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
            })
        });
        // The desktop itself draws on the processor, and the systems had
        // Flatpaks of their own before Compatibility.
        let flatpaks = flatpaks.iter().filter(|app| {
            app.id != "org.derisk.Shell" && Guest::ALL.iter().all(|guest| guest.id() != app.id)
        });
        let flatpaks = flatpaks.map(|app| Self {
            id: app.id.clone(),
            name: app.name.clone(),
        });
        let systems = systems.iter().map(|guest| Self {
            id: guest.id().to_owned(),
            name: guest.name().to_owned(),
        });
        let mut all: Vec<_> = entries.chain(flatpaks).chain(systems).collect();
        all.sort_by_key(|app| app.name.to_lowercase());
        all
    }
}

impl SettingsApp {
    /// The apps with a switch, read the first time they are asked for.
    pub fn graphics_apps(&mut self) -> &[GraphicsApp] {
        if self.privacy.apps().is_none() {
            self.privacy.scan();
        }
        let flatpaks = self.privacy.apps().unwrap_or_default();
        self.drawing.get_or_insert_with(|| {
            let systems: Vec<_> = Guest::ALL.into_iter().filter(|g| g.is_here()).collect();
            GraphicsApp::all(
                desktop::scan(&desktop::application_dirs()),
                flatpaks,
                &systems,
            )
        })
    }

    /// Whether the app `id` may use the graphics card.
    #[must_use]
    pub fn draws_with_card(&self, id: &str) -> bool {
        self.settings.graphics.allows(id)
            && self.flatpak(id).is_none_or(|(_, app)| {
                let global = self.privacy.global();
                app.effective(global, Key::Devices, "dri").is_some()
            })
    }

    /// Lets the app `id` use the graphics card, or not. For a Flatpak app
    /// that is an override of Flatpak's, kept at once. derisk's own have the
    /// setting too: the image's copy opens for some files, and Android,
    /// Windows and Apple's systems run outside their Flatpaks.
    pub fn draw_with_card(&mut self, id: &str, on: bool) {
        let packed = self.flatpak(id).map(|(index, app)| (index, app.clone()));
        if on || packed.is_none() || id.starts_with("org.derisk.") {
            self.settings.graphics.allow(id, on);
        }
        if let Some((index, mut app)) = packed {
            app.switch(self.privacy.global(), Key::Devices, "dri", on);
            self.privacy.save_app(index, app);
        }
    }

    fn flatpak(&self, id: &str) -> Option<(usize, &App)> {
        let mut apps = self.privacy.apps().unwrap_or_default().iter().enumerate();
        apps.find(|(_, app)| app.id == id)
    }
}

#[cfg(test)]
mod tests;
