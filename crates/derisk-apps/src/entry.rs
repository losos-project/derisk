//! The core apps' `.desktop` files, as this computer has them.

use derisk_desktop::desktop::DesktopEntry;
use derisk_guests::Guest;
use derisk_words::Words;

use crate::{APPS, AppInfo, COMPATIBILITY};

impl AppInfo {
    /// The app's `.desktop` file, or `None` where the app has nothing to
    /// show. Compatibility opens the pages of the systems this computer has,
    /// and is not listed where there is none.
    #[must_use]
    pub fn entry(&self) -> Option<DesktopEntry> {
        self.entry_with(Guest::is_here)
    }

    /// [`AppInfo::entry`] on a computer that has the systems `here` says.
    fn entry_with(&self, here: impl Fn(Guest) -> bool) -> Option<DesktopEntry> {
        let mut entry = DesktopEntry::parse(&self.desktop_id(), self.desktop_file)?;
        let texts = [&mut entry.name, &mut entry.generic_name, &mut entry.comment];
        let names = entry.actions.iter_mut().map(|action| &mut action.name);
        for text in texts.into_iter().chain(names) {
            if let Some(translated) = Words::known(text) {
                translated.clone_into(text);
            }
        }
        if self.id == COMPATIBILITY {
            entry
                .actions
                .retain(|action| Guest::called(&action.id).is_some_and(&here));
            if entry.actions.is_empty() {
                return None;
            }
        }
        Some(entry)
    }

    /// The core apps this computer lists, in launcher order.
    pub fn listed() -> impl Iterator<Item = DesktopEntry> {
        APPS.iter().filter_map(Self::entry)
    }
}

#[cfg(test)]
mod tests {
    use derisk_guests::Guest;

    use crate::{AppInfo, COMPATIBILITY, FILES, find};

    fn actions(app: &AppInfo, here: &[Guest]) -> Option<Vec<String>> {
        let entry = app.entry_with(|guest| here.contains(&guest))?;
        Some(entry.actions.into_iter().map(|action| action.id).collect())
    }

    #[test]
    fn compatibility_has_an_action_for_each_system_that_is_here() {
        let app = find(COMPATIBILITY).unwrap();
        let every: Vec<_> = Guest::ALL.map(|guest| guest.key().to_owned()).into();
        assert_eq!(actions(app, &Guest::ALL), Some(every));
        let one = actions(app, &[Guest::Windows]).unwrap();
        assert_eq!(one, ["windows"]);
        assert_eq!(actions(app, &[]), None);
        // The others are here whatever the systems are.
        assert!(actions(find(FILES).unwrap(), &[]).is_some());
    }

    #[test]
    fn each_action_is_called_what_its_system_is() {
        let entry = find(COMPATIBILITY).unwrap().entry_with(|_| true).unwrap();
        for (action, guest) in entry.actions.iter().zip(Guest::ALL) {
            assert_eq!(action.name, guest.name());
        }
    }
}
