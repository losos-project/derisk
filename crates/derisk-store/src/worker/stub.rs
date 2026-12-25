//! A browser has no flatpak and no threads to run it on: nothing is ever
//! done, and the app says so.

use super::{Event, Order};

pub(crate) struct Worker;

impl Worker {
    pub fn start() -> Worker {
        Worker
    }

    pub fn send(&self, _: Order) -> bool {
        false
    }

    pub fn cancel(&self) {}

    pub fn icon(&self, _: &str, _: u32) -> bool {
        false
    }

    pub fn reviews(&self, _: &str) -> bool {
        false
    }

    pub fn events(&self) -> impl Iterator<Item = Event> + '_ {
        std::iter::empty()
    }
}
