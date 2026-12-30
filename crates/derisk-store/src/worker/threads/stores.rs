//! Other systems' stores: reading their lists, asking them, and carrying
//! out the orders for their apps.

use std::{collections::HashSet, sync::Arc};

use crossbeam_channel::{Receiver, Sender};

use super::{
    super::{Event, Question, Told},
    icons,
    orders::Orders,
};
use crate::{
    Next, Shelves, Source, Trials,
    appstream::{self, Component, Language},
    flatpak::{Stop, Stops},
    stores::{self, CATALOGUES, Ended, Programs, Tor},
};

/// What asks them, on threads of its own.
#[derive(Clone)]
pub(super) struct Asker {
    pub(super) programs: Arc<dyn Programs>,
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
            list.map(|list| self.parse(&list)).unwrap_or_default()
        });
        let shelves = Shelves::new(components).with_trials(self.trials());
        self.tell(Told::Shelves(Box::new(shelves)));
    }

    /// What came of testing the Android apps, where flatpak has it.
    fn trials(&self) -> Option<Trials> {
        let system = "/var/lib/flatpak".to_owned();
        let own = format!("{}/flatpak", self.programs.data());
        let mut paths = [system, own]
            .map(|at| Trials::path(&at, "android"))
            .into_iter();
        let bytes = paths.find_map(|path| self.programs.read(&path).ok())?;
        Trials::parse(&bytes)
            .inspect_err(|error| tracing::warn!(%error, "cannot read the Android test results"))
            .ok()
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
            }
        }
    }

    /// Gets the icons of the apps asked for, by ID.
    pub(super) fn icons(&self, ids: &Receiver<String>) {
        while let Ok(file) = ids.recv() {
            let image = file.split_once('/').and_then(|(source, id)| {
                let path = self.run(&["icon", source, id]).ok()?;
                icons::decode(&self.programs.read(path.trim()).ok()?)
            });
            if self.events.send(Event::Icon { file, image }).is_err() {
                return;
            }
        }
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

    fn run(&self, args: &[&str]) -> Result<String, Ended> {
        self.programs
            .run(CATALOGUES, args, &self.stops.last(), &mut |_| {})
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

impl Orders<'_> {
    /// Installs app `id` from `source` in the system it is for.
    pub(super) fn get(&self, source: Source, id: &str, name: &str) -> Result<String, String> {
        self.stoppable(&format!("Installing {name}"));
        let ran = self.program(CATALOGUES, &["install", source.key(), id], &self.stop);
        self.stores.phone();
        self.next(ran, source, id)
            .map(|()| format!("Installed {name}"))
    }

    /// Opens app `id`'s page in the store its system has.
    pub(super) fn page(&self, source: Source, id: &str) -> Result<String, String> {
        self.stoppable(&format!("Opening the {}", source.name()));
        let ran = self.program(CATALOGUES, &["page", source.key(), id], &self.stop);
        self.next(ran, source, id).map(|()| String::new())
    }

    /// Says what can be done about `ran` when that is known.
    fn next(&self, ran: Result<String, Ended>, source: Source, id: &str) -> Result<(), String> {
        let Err(ended) = ran else {
            return Ok(());
        };
        let next = match ended.code {
            Some(Ended::NOT_SET_UP) if source.platform().app().is_some() => {
                Some(Next::SetUp(source.platform()))
            }
            Some(Ended::OWN_STORE) => Some(Next::OwnStore(source, id.to_owned())),
            _ => None,
        };
        if let Some(next) = next {
            self.tell(Event::Next(next));
        }
        Err(ended.why)
    }

    /// Turns Tor for the stores on or off, for the whole computer.
    pub(super) fn tor(&self, on: bool) -> Result<String, String> {
        let unit = format!("losos-store-tor@{}.service", if on { "on" } else { "off" });
        self.doing(if on {
            "Turning Tor on"
        } else {
            "Turning Tor off"
        });
        let ran = self.program("losos-system", &["start", &unit], &self.never);
        self.stores.tell_tor();
        ran.map(|_| String::new()).map_err(|ended| ended.why)
    }

    /// Starts `program`, whose own window says how it goes.
    pub(super) fn start(&self, program: &str, args: &[&str]) -> Result<String, String> {
        let started = self.stores.programs.start(program, args);
        started.map(|()| String::new())
    }

    fn program(&self, program: &str, args: &[&str], stop: &Stop) -> Result<String, Ended> {
        let programs = &self.stores.programs;
        programs.run(program, args, stop, &mut |line| self.printed(line))
    }
}
