//! What the threads tell the store, taken in between frames.

use image::RgbaImage;

use super::{Said, StoreModel};
use crate::{flatpak::Installed, when::When, worker::Event};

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
        for event in events {
            match event {
                Event::Doing { what, stoppable } => {
                    self.doing = Some(what);
                    self.stoppable = stoppable;
                    self.progress = None;
                    self.line.clear();
                }
                Event::Catalog(Ok(catalog)) => {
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
                    self.status = Some(Err(format!("{name} did not open: {error}")));
                }
                Event::Icon { file, image } => icons.push((file, image)),
                Event::Reviews { id, reviews } => {
                    let said = match reviews {
                        Ok(reviews) => Said::Ready(reviews),
                        Err(error) => Said::Failed(error),
                    };
                    self.said.insert(id, said);
                }
            }
        }
        (any, icons)
    }

    /// Takes in the installed apps. The list from before stays when flatpak
    /// could not make a new one.
    fn list(&mut self, installed: Result<Vec<Installed>, String>) {
        match installed {
            Ok(installed) => {
                self.installed = installed.into_iter().map(|i| (i.id.clone(), i)).collect();
                self.updates.retain(|id| self.installed.contains_key(id));
                self.installed_error = None;
            }
            Err(error) => self.installed_error = Some(error),
        }
    }

    /// Takes in the `asked`th check's answer, unless a later one is here.
    /// The updates already known stay when it could not reach Flathub.
    fn checked(&mut self, asked: u64, updates: Result<Vec<String>, String>) {
        if asked < self.updates_asked {
            return;
        }
        self.updates_asked = asked;
        self.updates_error = updates.map(|updates| self.updates = updates).err();
    }

    /// Asks the icon thread for `file` at `size` the first time, and says
    /// whether it did.
    pub fn ask_icon(&mut self, file: &str, size: u32) -> bool {
        if self.icons_asked.contains(file) || !self.worker.icon(file, size) {
            return false;
        }
        self.icons_asked.insert(file.to_owned());
        true
    }

    /// Asks for app `id`'s ratings and reviews the first time, and again
    /// once a failure was forgotten; they are in `said` when they arrive.
    pub fn ask_reviews(&mut self, id: &str) {
        if !self.said.contains_key(id) && self.worker.reviews(id) {
            self.said.insert(id.to_owned(), Said::Asked);
        }
    }

    /// Forgets the reviews that could not be had, so that a page opened
    /// again, or a refresh, asks for them once more.
    pub(super) fn forget_failed(&mut self) {
        self.said.retain(|_, said| !matches!(said, Said::Failed(_)));
    }

    /// Whether the threads still owe an answer, so the window should look
    /// again soon.
    #[must_use]
    pub fn waiting(&self) -> bool {
        self.doing.is_some() || self.said.values().any(|said| matches!(said, Said::Asked))
    }
}
