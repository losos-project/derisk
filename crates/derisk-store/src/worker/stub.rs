//! A browser has no flatpak and no threads to run it on: nothing is ever
//! done, and the app says so.

use super::{Event, Order, Question, Wanted};

pub(crate) struct Worker {
    /// Whether flatpak can be asked, which here it never can.
    available: bool,
}

impl Worker {
    pub fn start() -> Worker {
        Worker { available: false }
    }

    pub fn send(&self, _: Order) -> bool {
        self.available
    }

    pub fn cancel(&self) {
        debug_assert!(!self.available, "nothing runs, so nothing is cancelled");
    }

    pub fn icon(&self, _: &str, _: u32) -> bool {
        self.available
    }

    pub fn want(&self, _: Wanted) -> bool {
        self.available
    }

    pub fn ask(&self, _: Question) -> bool {
        self.available
    }

    pub fn events(&self) -> impl Iterator<Item = Event> + '_ {
        std::iter::empty().take_while(|_| self.available)
    }
}
