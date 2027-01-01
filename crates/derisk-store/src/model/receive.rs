//! What the threads tell the store, taken in between frames.

use derisk_words::t;
use std::sync::Arc;

use image::RgbaImage;

use super::{Said, StoreModel};
use crate::{
    App, Developer,
    appstream::Component,
    flatpak::Installed,
    when::When,
    worker::{Event, Told},
};

/// An icon the thread decoded, by its file: its picture, or `None`.
pub type IconEvent = (String, Option<RgbaImage>);

impl StoreModel {
    /// Takes in everything the threads sent since the last call, and
    /// returns whether there was anything, with the icons among it for the
    /// window to turn into pictures.
    pub fn receive(&mut self) -> (bool, Vec<IconEvent>) {
        let events: Vec<Event> = self.worker.events().collect();
        let any = !events.is_empty();
        let mut icons = Vec::new();
        self.ask_stores();
        for event in events {
            match event {
                Event::Doing { what, stoppable } => {
                    self.doing = Some(what);
                    self.stoppable = stoppable;
                    self.progress = None;
                    self.line.clear();
                }
                Event::Themed(themed) => self.pictures.take(themed),
                Event::Catalog(Ok(catalog)) => {
                    self.pictures.forget();
                    self.catalog_error = None;
                    self.results = None;
                    self.feed = catalog
                        .news(When::now(), |_| true)
                        .into_iter()
                        .map(|news| news.app.id().to_owned())
                        .collect();
                    self.catalog = Some(catalog);
                }
                Event::Catalog(Err(error)) => self.catalog_error = Some(error),
                Event::Installed(installed) => self.list(installed),
                Event::Updates { asked, updates } => self.checked(asked, updates),
                Event::Updated(Some(id)) => self.updates.retain(|update| *update != id),
                Event::Updated(None) => self.updates.clear(),
                Event::Idle => {
                    self.doing = None;
                    self.stoppable = false;
                    self.progress = None;
                }
                Event::Line { line, progress } => {
                    self.line = line;
                    if progress.is_some() {
                        self.progress = progress;
                    }
                }
                Event::Done(done) => {
                    self.doing = None;
                    self.stoppable = false;
                    self.progress = None;
                    // An app that was opened says nothing, and may have
                    // said already that it did not open.
                    if done != Ok(String::new()) {
                        self.status = Some(done);
                    }
                }
                Event::Unopened { id, error } => {
                    let name = self.name(&id);
                    self.status = Some(Err(t!("%{name} did not open: %{error}", name, error)));
                }
                Event::Icon { file, image } => {
                    self.wanted.remove(&file);
                    if image.is_none() {
                        self.pictures.miss(&file);
                    }
                    icons.push((file, image));
                }
                Event::Facts { whole, facts } => {
                    self.wanted.remove(&whole);
                    self.facts.insert(whole, facts);
                }
                Event::Reviews { id, reviews } => {
                    let said = match reviews {
                        Ok(reviews) => Said::Ready(reviews),
                        Err(error) => Said::Failed(error),
                    };
                    self.said.insert(id, said);
                }
                Event::Developer { id, found } => {
                    self.developers.insert(id, found.into());
                }
                Event::Next(next) => self.next = Some(next),
                Event::Stores(told) => self.told(told),
            }
        }
        (any, icons)
    }

    /// Takes in the installed apps. The list from before stays when flatpak
    /// could not make a new one.
    fn list(&mut self, installed: Result<Vec<Installed>, String>) {
        match installed {
            Ok(installed) => {
                let own = installed.iter().map(|i| (i.id.clone(), App::installed(i)));
                self.own = Arc::new(own.collect());
                self.pictures.forget_those(self.own.keys());
                self.installed = installed.into_iter().map(|i| (i.id.clone(), i)).collect();
                self.updates.retain(|id| self.installed.contains_key(id));
                self.installed_error = None;
            }
            Err(error) => self.installed_error = Some(error),
        }
    }

    /// Takes in the `asked`th check's answer, unless a later one is here.
    /// The updates already known stay when it could not reach the remotes.
    fn checked(&mut self, asked: u64, updates: Result<Vec<String>, String>) {
        if asked < self.updates_asked {
            return;
        }
        self.updates_asked = asked;
        self.updates_error = updates.map(|updates| self.updates = updates).err();
    }

    /// Takes in what is known of other systems' apps.
    fn told(&mut self, told: Told) {
        match told {
            Told::Shelves(shelves) => {
                self.stores.shelves = Some(Arc::new(*shelves));
                self.pictures.forget();
                // What they were asked for is not on the new shelves.
                self.stores.asked.clear();
            }
            Told::Tor(tor) => self.stores.tor = tor,
            Told::Phone(packages) => self.stores.phone = packages,
            Told::Package(path, about) => self.looked_into(&path, about),
            Told::HandedOver(path, done) => self.handed_over(&path, done),
            Told::More(components) => self.shelve(components),
            Told::Found {
                source,
                words,
                found,
            } => {
                let asked = self.stores.asked.get_mut(&source);
                let Some(asked) = asked.filter(|asked| asked.words == words) else {
                    return;
                };
                let ids = |found: &Vec<Component>| found.iter().map(|c| c.id.clone()).collect();
                asked.answer = Some(found.as_ref().map(ids).map_err(Clone::clone));
                self.shelve(found.unwrap_or_default());
            }
        }
        self.results = None;
    }

    fn shelve(&mut self, components: Vec<Component>) {
        if let Some(shelves) = &mut self.stores.shelves {
            Arc::make_mut(shelves).add(components);
        }
    }

    /// Asks the icon thread for `file` the first time, and says whether it
    /// did.
    pub fn ask_icon(&mut self, file: &str) -> bool {
        if self.icons_asked.contains(file) || !self.worker.icon(file) {
            return false;
        }
        self.icons_asked.insert(file.to_owned());
        true
    }

    /// Whether the threads still owe an answer, so the window should look
    /// again soon.
    #[must_use]
    pub fn waiting(&self) -> bool {
        self.doing.is_some()
            || self.asking()
            || self.looking()
            || !self.wanted.is_empty()
            || self
                .developers
                .values()
                .any(|developer| matches!(developer, Developer::Asked))
            || self.said.values().any(|said| matches!(said, Said::Asked))
    }
}
