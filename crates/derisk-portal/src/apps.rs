//! The installed apps, as people know them.

use derisk_desktop::desktop::{DesktopEntry, application_dirs};
use derisk_dialogs::App;
use derisk_words::t;

/// Where a portal finds what the frontend names by its ID.
pub struct Apps;

impl Apps {
    /// The app `id`, if this system has it. Apps of a machine it does not.
    #[must_use]
    pub fn entry(id: &str) -> Option<DesktopEntry> {
        // The ID of a file, and no way to another folder.
        if id.is_empty() || id.contains('/') {
            return None;
        }
        let file = format!("{id}.desktop");
        application_dirs().into_iter().find_map(|folder| {
            let text = std::fs::read_to_string(folder.join(&file)).ok()?;
            DesktopEntry::parse(&file, &text)
        })
    }

    /// What a question calls the app `id`: its name, or the ID where nobody
    /// knows the name.
    #[must_use]
    pub fn name(id: &str) -> String {
        match Self::entry(id) {
            Some(entry) => entry.name,
            None if id.is_empty() => t!("An app").to_owned(),
            None => id.to_owned(),
        }
    }

    /// The apps `ids` that there are, `first` before the others.
    pub fn offered(ids: Vec<String>, first: &str) -> impl Iterator<Item = App> + use<> {
        let (chosen, others): (Vec<_>, Vec<_>) = ids.into_iter().partition(|id| id == first);
        chosen.into_iter().chain(others).filter_map(|id| {
            let entry = Self::entry(&id)?;
            Some(App::new(id, entry.name, entry.icon))
        })
    }
}
