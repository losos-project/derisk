//! The updates that are downloading, for the top bar to show.

use std::collections::BTreeMap;

use derisk_bar::{Update, Updated};

/// Who tells of an update.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Teller {
    /// A service of the system that downloads it, by its name.
    Unit(String),
    /// An app on the agent socket, by its connection.
    Connection(u64),
    /// A headless agent, which has no connection.
    Agent,
}

/// What each [`Teller`] says is downloading.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Updates(BTreeMap<Teller, Update>);

impl Updates {
    /// Takes in what `teller` downloads now, or that it does no longer.
    /// Returns whether that is news.
    pub fn told(&mut self, teller: Teller, update: Option<Update>) -> bool {
        match update {
            Some(update) => self.0.insert(teller, update) != Some(update),
            None => self.0.remove(&teller).is_some(),
        }
    }

    /// One for the system and one for apps, whichever there are. Of several
    /// at once it is the one with the most still to come.
    pub fn shown(&self) -> impl Iterator<Item = Update> + '_ {
        [Updated::System, Updated::Apps]
            .into_iter()
            .filter_map(|of| {
                let all = self.0.values().filter(|update| update.of == of);
                all.min_by_key(|update| update.percent).copied()
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_kind_shows_once_until_all_of_it_is_here() {
        let mut updates = Updates::default();
        let apps = |percent| Update {
            of: Updated::Apps,
            percent: Some(percent),
        };
        let service = || Teller::Unit("apps.service".into());
        assert!(updates.told(service(), Some(apps(60))));
        assert!(!updates.told(service(), Some(apps(60))));
        assert!(updates.told(Teller::Connection(3), Some(apps(20))));
        assert_eq!(updates.shown().collect::<Vec<_>>(), [apps(20)]);

        let system = Update {
            of: Updated::System,
            percent: None,
        };
        updates.told(Teller::Unit("system.service".into()), Some(system));
        assert!(updates.told(Teller::Connection(3), None));
        assert!(!updates.told(Teller::Connection(3), None));
        assert_eq!(updates.shown().collect::<Vec<_>>(), [system, apps(60)]);
    }
}
