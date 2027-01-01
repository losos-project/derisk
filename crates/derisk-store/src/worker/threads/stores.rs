//! Other systems' stores: reading their lists, and asking them.

use std::{collections::HashSet, path::Path, sync::Arc};

use crossbeam_channel::{Receiver, Sender};

use super::{
    super::{Event, Question, Told},
    computer::Computer,
    icons,
};
use crate::{
    Package, Shelves, Source, Trials,
    appstream::{self, Component, Language},
    flatpak::Stops,
    package::PACKAGES,
    stores::{self, CATALOGUES, Ended, Programs, Tor},
};

/// What asks them, on threads of its own.
#[derive(Clone)]
pub(super) struct Asker {
    pub(super) programs: Arc<dyn Programs>,
    pub(super) computer: Computer,
    pub(super) events: Sender<Event>,
    pub(super) language: Language,
    /// What ends the programs it runs.
    pub(super) stops: Stops,
}

impl Asker {
    /// How many stores are asked at once, and how many icons.
    pub(super) const THREADS: usize = 3;

    /// Reads the lists, on a computer that has `losos-catalogues`.
    pub(super) fn load(&self) {
        let Some(tor) = self.tor() else {
            return;
        };
        self.tell(Told::Tor(Some(tor)));
        self.phone();
        let listed = Source::ALL.into_iter().filter(|source| source.is_listed());
        // Without a list yet, as on a new computer, a store has no apps.
        let components = listed.flat_map(|source| {
            let list = self.programs.read(&stores::list_path(source));
            list.map_or_default(|list| self.parse(&list))
        });
        let shelves = Shelves::new(components).with_trials(self.trials());
        self.tell(Told::Shelves(Box::new(shelves)));
    }

    /// What came of testing the Android apps, where flatpak has it.
    fn trials(&self) -> Option<Trials> {
        let setup = self.computer.setup().ok()?;
        Trials::find(&setup, "android", |path| self.programs.read(path))
    }

    /// Answers `questions` until the app has gone.
    pub(super) fn answer(&self, questions: &Receiver<Question>) {
        while let Ok(question) = questions.recv() {
            match question {
                Question::Search(source, words) => {
                    let found = self.ask(&["search", source.key(), &words]);
                    self.tell(Told::Found {
                        source,
                        words,
                        found,
                    });
                }
                Question::About(source, id) => {
                    // The page has what the search said of it already.
                    match self.ask(&["about", source.key(), &id]) {
                        Ok(more) => self.tell(Told::More(more)),
                        Err(error) => tracing::warn!(%id, %error, "cannot read more of an app"),
                    }
                    self.phone();
                }
                Question::Package(path) => {
                    let about = self.package(&path);
                    self.tell(Told::Package(path, about));
                }
                Question::HandOver(path, package) => {
                    let done = self.hand_over(&path, &package);
                    self.tell(Told::HandedOver(path, done));
                }
            }
        }
    }

    /// Has the file at `path` looked into, as it is never read here.
    fn package(&self, path: &Path) -> Result<Package, String> {
        let file = path.to_string_lossy();
        let about = self.running(PACKAGES, &["about", &file]);
        Package::parse(&about.map_err(|ended| ended.why)?)
    }

    /// Hands the package at `path` to the system it is for. A setup takes up
    /// to an hour, so nothing waits for that: notifications tell the rest.
    /// Closing the store stops neither.
    pub(super) fn hand_over(&self, path: &Path, package: &Package) -> Result<String, String> {
        let file = path.to_string_lossy();
        let args = ["install", &file];
        if package.setup.is_some() {
            self.programs.start(PACKAGES, &args)?;
        } else {
            let ran = self.running(PACKAGES, &args);
            ran.map_err(|ended| ended.why)?;
        }
        Ok(package.done())
    }

    /// Gets the icons of the apps asked for, by ID.
    pub(super) fn icons(&self, ids: &Receiver<String>) {
        while let Ok(file) = ids.recv() {
            let image = file.split_once('/').and_then(|(source, id)| {
                let bytes = self.file(&["icon", source, id]).ok()?;
                icons::decode(&bytes, icons::ICON)
            });
            if self.events.send(Event::Icon { file, image }).is_err() {
                return;
            }
        }
    }

    /// The bytes of `source`'s screenshot at `address`.
    pub(super) fn screenshot(&self, source: Source, address: &str) -> Result<Vec<u8>, String> {
        self.file(&["screenshot", source.key(), address])
    }

    /// The file whose name `losos-catalogues` prints.
    fn file(&self, args: &[&str]) -> Result<Vec<u8>, String> {
        let path = self.run(args).map_err(|ended| ended.why)?;
        self.programs.read(path.trim())
    }

    /// Says how the stores are reached now.
    pub(super) fn tell_tor(&self) {
        self.tell(Told::Tor(self.tor()));
    }

    /// Lists what the virtual Android phone has: a line per app, its
    /// package first.
    pub(super) fn phone(&self) {
        let path = format!("{}/android-app-support/apps.tsv", self.programs.data());
        let list = self.programs.read(&path).unwrap_or_default();
        let list = String::from_utf8_lossy(&list);
        let packages = list.lines().filter_map(|line| line.split('\t').next());
        let packages: HashSet<String> = packages.map(str::to_owned).collect();
        self.tell(Told::Phone(packages));
    }

    fn tor(&self) -> Option<Tor> {
        self.run(&["route"]).ok().and_then(|out| Tor::parse(&out))
    }

    fn ask(&self, args: &[&str]) -> Result<Vec<Component>, String> {
        let answer = self.run(args).map_err(|ended| ended.why)?;
        Ok(self.parse(answer.as_bytes()))
    }

    pub(super) fn run(&self, args: &[&str]) -> Result<String, Ended> {
        self.running(CATALOGUES, args)
    }

    fn running(&self, program: &str, args: &[&str]) -> Result<String, Ended> {
        self.programs
            .run(program, args, &self.stops.last(), &mut |_| {})
    }

    fn parse(&self, xml: &[u8]) -> Vec<Component> {
        appstream::parse(xml, &self.language)
            .inspect_err(|error| tracing::warn!(%error, "cannot read a store's apps"))
            .unwrap_or_default()
    }

    fn tell(&self, told: Told) {
        let _ = self.events.send(Event::Stores(told));
    }
}
