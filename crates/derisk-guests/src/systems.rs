//! Every system's page in one app: which are listed, and which is shown.

use std::time::Duration;

use crate::{Guest, GuestModel, State, Status};

/// The systems this computer can have, and the one whose page is shown.
#[derive(Debug, Default)]
pub struct Systems {
    pages: Vec<GuestModel>,
    /// The entry of the list that the person chose. Until then it is that of
    /// a system they use.
    chosen: Option<Guest>,
    /// Which system they picked of an entry that has several.
    picked: Option<Guest>,
    /// The page whose thread was told it is on screen.
    told: Option<Guest>,
}

impl Systems {
    /// Starts asking each system this computer has the program of. `asked`
    /// is the one to show.
    #[must_use]
    pub fn new(asked: Option<Guest>) -> Self {
        let here = |guest: &Guest| guest.is_here() || asked == Some(*guest);
        let pages = Guest::ALL.into_iter().filter(here).map(GuestModel::new);
        let mut systems = Self {
            pages: pages.collect(),
            ..Self::default()
        };
        match asked {
            // The entry's own name leaves open which of its systems.
            Some(guest) if guest == guest.entry() => systems.choose(guest),
            Some(guest) => systems.pick(guest),
            None => systems.tell(),
        }
        systems
    }

    /// The systems that answer, and those of the entry that was asked for,
    /// whose page says why they do not.
    fn answering(&self) -> impl Iterator<Item = &GuestModel> {
        let chosen = self.chosen;
        self.pages
            .iter()
            .filter(move |page| page.unavailable.is_none() || Some(page.guest.entry()) == chosen)
    }

    /// The list: a page for each entry, of the system that stands for it.
    pub fn listed(&self) -> impl Iterator<Item = &GuestModel> {
        let entries = Guest::ALL.into_iter();
        let entries = entries.filter(|guest| *guest == guest.entry());
        entries.filter_map(|entry| self.standing(entry))
    }

    /// The systems to pick from under `page`'s entry.
    pub fn versions(&self, page: &GuestModel) -> impl Iterator<Item = &GuestModel> {
        let entry = page.guest.entry();
        let answering = self.pages.iter().filter(|page| page.unavailable.is_none());
        answering.filter(move |page| page.guest.entry() == entry)
    }

    /// The status whose word `page` has in the list: that of another system
    /// of its entry while its own has none.
    #[must_use]
    pub fn told_of<'a>(&'a self, page: &'a GuestModel) -> &'a Status {
        let says = |page: &&GuestModel| page.status.mark().is_some();
        let other = || self.versions(page).find(says);
        let page = Some(page).filter(says).or_else(other).unwrap_or(page);
        &page.status
    }

    /// The system that stands for `entry`: the one picked, else one in use.
    fn standing(&self, entry: Guest) -> Option<&GuestModel> {
        let mut pages = self.answering().collect::<Vec<_>>();
        pages.retain(|page| page.guest.entry() == entry);
        // One that does not answer stands only where none does.
        pages.sort_by_key(|page| page.unavailable.is_some());
        let mut all = pages.iter().copied();
        all.find(|page| Some(Self::of(page)) == self.picked)
            .or_else(|| Self::in_use(&pages))
            .or_else(|| pages.first().copied())
    }

    /// The first that is running, that is being set up or that is set up.
    fn in_use<'a>(pages: &[&'a GuestModel]) -> Option<&'a GuestModel> {
        let first = |wanted: fn(State) -> bool| {
            let mut pages = pages.iter().copied();
            pages.find(|page| wanted(page.status.state))
        };
        first(|state| state == State::Running)
            .or_else(|| first(|state| state == State::SettingUp))
            .or_else(|| first(State::is_set_up))
    }

    /// The page shown: that of the chosen entry, else of the first system
    /// that is in use or listed.
    #[must_use]
    pub fn shown(&self) -> Option<&GuestModel> {
        let listed = self.listed().collect::<Vec<_>>();
        self.chosen
            .and_then(|entry| self.standing(entry))
            .or_else(|| Self::in_use(&listed))
            .or_else(|| listed.first().copied())
    }

    /// [`Systems::shown`], to act on. It stays shown from then on.
    pub fn shown_mut(&mut self) -> Option<&mut GuestModel> {
        let guest = Self::of(self.shown()?);
        self.pick(guest);
        self.pages.iter_mut().find(|page| Self::of(page) == guest)
    }

    /// Shows the entry of `guest` in the list, with the system it had.
    pub fn choose(&mut self, guest: Guest) {
        self.chosen = Some(guest.entry());
        self.tell();
    }

    /// Shows the page of `guest` itself, one of its entry's systems.
    pub fn pick(&mut self, guest: Guest) {
        // The pick among one entry's systems outlasts a look at another.
        if guest.versions().count() > 1 {
            self.picked = Some(match guest {
                Guest::PureDarwin => Guest::MacOs,
                guest => guest,
            });
        }
        self.choose(guest);
    }

    /// Takes in what every system's thread has said. Once each has, the page
    /// shown no longer changes by itself.
    pub fn receive(&mut self) {
        for page in &mut self.pages {
            page.receive();
        }
        if self.pages.iter().all(GuestModel::has_answered)
            && let Some(guest) = self.shown().map(Self::of)
        {
            self.pick(guest);
        }
        self.tell();
    }

    /// How soon to call [`Systems::receive`] again.
    #[must_use]
    pub fn refresh_after(&self) -> Duration {
        let soon = Duration::from_millis(100);
        match self.shown() {
            Some(page) if page.has_answered() => page.refresh_after(),
            _ => soon,
        }
    }

    /// The system whose page it is, whichever of macOS's two runs there.
    fn of(page: &GuestModel) -> Guest {
        match page.guest {
            Guest::PureDarwin => Guest::MacOs,
            guest => guest,
        }
    }

    /// Whether `page` is the one shown.
    #[must_use]
    pub fn is_shown(&self, page: &GuestModel) -> bool {
        self.shown().is_some_and(|shown| shown.guest == page.guest)
    }

    fn tell(&mut self) {
        let shown = self.shown().map(Self::of);
        if self.told != shown {
            for page in &self.pages {
                let guest = Some(Self::of(page));
                if guest == shown || guest == self.told {
                    page.show(guest == shown);
                }
            }
            self.told = shown;
        }
    }
}

#[cfg(test)]
mod tests;
