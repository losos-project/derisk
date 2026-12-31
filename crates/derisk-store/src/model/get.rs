//! What the store does with an app of another system.

use super::{Next, StoreModel};
use crate::{App, Platform, Source, Way, stores::Tor, worker::Order};

impl StoreModel {
    /// Installs app `id` in its system, or opens its page in that system's
    /// own store, whichever its store allows. False when it is not an app
    /// of another system.
    pub(super) fn get(&mut self, id: &str) -> bool {
        let apps = self.apps();
        let Some((app, offer)) = apps.get(id).and_then(|app| Some((app, app.offer()?))) else {
            return false;
        };
        let (source, id) = (offer.source, offer.id.clone());
        match source.way() {
            Way::Install => {
                let name = app.component.name.clone();
                self.order(Order::Get { source, id, name });
            }
            Way::Page => self.order(Order::Page(source, id)),
            Way::Show => {}
        }
        true
    }

    /// Whether app `id` is on the virtual Android phone.
    #[must_use]
    pub fn on_phone(&self, id: &str) -> bool {
        self.package(id).is_some()
    }

    fn package(&self, id: &str) -> Option<String> {
        let apps = self.apps();
        let package = &apps.get(id).and_then(App::offer)?.package;
        self.stores.phone.get(package).cloned()
    }

    /// Opens app `id` from the virtual Android phone. False when it is not
    /// on it.
    pub(super) fn open_on_phone(&mut self, id: &str) -> bool {
        let package = self.package(id);
        let there = package.is_some();
        if let Some(package) = package {
            self.order(Order::Phone(package));
        }
        there
    }

    /// Does what the last order left to do.
    pub fn go_on(&mut self) {
        match self.next.take() {
            Some(Next::SetUp(platform)) => self.set_up(platform),
            Some(Next::OwnStore(source, id)) => self.order(Order::Page(source, id)),
            None => {}
        }
    }

    /// Opens the page that sets `platform` up.
    fn set_up(&mut self, platform: Platform) {
        if let Some(page) = platform.page() {
            self.order(Order::SetUp(page));
        }
    }

    /// Reaches the other systems' stores through Tor, or directly.
    pub fn set_tor(&mut self, on: bool) {
        self.order(Order::Tor(on));
    }

    /// Whether they are reached through Tor, where the person can choose.
    #[must_use]
    pub fn tor(&self) -> Option<bool> {
        match self.stores.tor? {
            Tor::Off => Some(false),
            Tor::On => Some(true),
            Tor::Always => None,
        }
    }

    /// The other stores that have the app `id`, with what it is called
    /// there, `id`'s own among them.
    #[must_use]
    pub fn choices(&self, id: &str) -> Vec<(Source, String)> {
        let entry = self.stores.shelves.as_ref().and_then(|s| s.entry(id));
        let offers = entry.map(crate::Entry::offers).unwrap_or_default();
        offers
            .iter()
            .filter_map(|app| Some((app.source()?, app.id().to_owned())))
            .collect()
    }
}
