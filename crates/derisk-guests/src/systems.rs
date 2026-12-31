//! Every system's page in one app: which are listed, and which is shown.

use std::time::Duration;

use crate::{Guest, GuestModel, State};

/// The systems this computer can have, and the one whose page is shown.
#[derive(Debug, Default)]
pub struct Systems {
    pages: Vec<GuestModel>,
    /// The page the person chose. Until then it is that of a system they use.
    chosen: Option<Guest>,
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
            chosen: asked,
            told: None,
        };
        systems.tell();
        systems
    }

    /// The systems to list: those that answer, and the one that was asked
    /// for, whose page says why it does not.
    pub fn listed(&self) -> impl Iterator<Item = &GuestModel> {
        let chosen = self.chosen;
        self.pages
            .iter()
            .filter(move |page| page.unavailable.is_none() || Some(Self::of(page)) == chosen)
    }

    /// The page shown: the chosen one, else that of the first system that is
    /// running, that is set up or that is listed.
    #[must_use]
    pub fn shown(&self) -> Option<&GuestModel> {
        let state = |wanted: fn(State) -> bool| {
            let mut pages = self.listed();
            pages.find(move |page| wanted(page.status.state))
        };
        self.listed()
            .find(|page| Some(Self::of(page)) == self.chosen)
            .or_else(|| state(|state| state == State::Running))
            .or_else(|| state(State::is_set_up))
            .or_else(|| self.listed().next())
    }

    /// [`Systems::shown`], to act on. It stays shown from then on.
    pub fn shown_mut(&mut self) -> Option<&mut GuestModel> {
        let guest = Self::of(self.shown()?);
        self.choose(guest);
        self.pages.iter_mut().find(|page| Self::of(page) == guest)
    }

    /// Shows `guest`'s page.
    pub fn choose(&mut self, guest: Guest) {
        self.chosen = Some(guest);
        self.tell();
    }

    /// Takes in what every system's thread has said. Once each has, the page
    /// shown no longer changes by itself.
    pub fn receive(&mut self) {
        for page in &mut self.pages {
            page.receive();
        }
        if self.chosen.is_none() && self.pages.iter().all(GuestModel::has_answered) {
            self.chosen = self.shown().map(Self::of);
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
mod tests {
    use super::*;

    /// The pages of three systems, which this computer has no program of.
    fn systems(states: [State; 3]) -> Systems {
        let guests = [Guest::Android, Guest::Windows, Guest::Ubuntu];
        let pages = guests.into_iter().zip(states).map(|(guest, state)| {
            let mut page = GuestModel::new(guest);
            page.status.state = state;
            page
        });
        Systems {
            pages: pages.collect(),
            ..Systems::default()
        }
    }

    #[test]
    fn a_system_in_use_is_shown_first() {
        let shown = |states| systems(states).shown().map(|page| page.guest);
        let new = State::New;
        assert_eq!(shown([new, new, new]), Some(Guest::Android));
        assert_eq!(shown([new, State::Off, new]), Some(Guest::Windows));
        let running = [new, State::Off, State::Running];
        assert_eq!(shown(running), Some(Guest::Ubuntu));
        assert!(Systems::default().shown().is_none());
    }

    #[test]
    fn a_page_stays_once_it_was_used() {
        let mut systems = systems([State::New; 3]);
        systems.shown_mut().unwrap().status.state = State::SettingUp;
        systems.pages[2].status.state = State::Running;
        assert_eq!(systems.shown().unwrap().guest, Guest::Android);
        systems.choose(Guest::Windows);
        assert_eq!(systems.shown().unwrap().guest, Guest::Windows);
        assert!(systems.is_shown(&systems.pages[1]));
    }

    #[test]
    fn a_system_whose_program_does_not_answer_is_left_out() {
        let mut systems = systems([State::New; 3]);
        systems.pages[0].unavailable = Some("It is not here.".into());
        assert_eq!(systems.listed().count(), 2);
        assert_eq!(systems.shown().unwrap().guest, Guest::Windows);
        // Unless someone asked for it, who then reads why.
        systems.choose(Guest::Android);
        assert_eq!(systems.listed().count(), 3);
        assert_eq!(systems.shown().unwrap().guest, Guest::Android);
    }

    #[test]
    fn macoss_page_is_puredarwins_too() {
        let mut systems = systems([State::New; 3]);
        systems.pages[1].guest = Guest::PureDarwin;
        systems.choose(Guest::MacOs);
        assert_eq!(systems.shown().unwrap().guest, Guest::PureDarwin);
    }
}
