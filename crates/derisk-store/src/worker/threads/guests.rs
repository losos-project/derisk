//! Carrying out the orders for other systems' apps.

use derisk_words::t;
use std::path::Path;

use super::{super::Event, orders::Orders};
use crate::{
    Next, Package, Source,
    flatpak::Stop,
    stores::{CATALOGUES, Ended},
};

impl Orders<'_> {
    /// Installs app `id` from `source` in the system it is for.
    pub(super) fn get(&self, source: Source, id: &str, name: &str) -> Result<String, String> {
        self.stoppable(&t!("Installing %{name}", name));
        let ran = self.program(CATALOGUES, &["install", source.key(), id], &self.stop);
        self.stores.phone();
        self.next(ran, source, id)
            .map(|()| t!("Installed %{name}", name))
    }

    /// Opens app `id`'s page in the store its system has.
    pub(super) fn page(&self, source: Source, id: &str) -> Result<String, String> {
        self.stoppable(&t!("Opening the %{name}", name = source.name()));
        let ran = self.program(CATALOGUES, &["page", source.key(), id], &self.stop);
        self.next(ran, source, id).map(|()| String::new())
    }

    /// Installs the Flatpak in the package at `path`.
    pub(super) fn package(&self, path: &Path, package: &Package) -> Result<String, String> {
        self.doing(&t!("Installing %{name}", name = package.name));
        self.stores.hand_over(path, package)
    }

    /// Says what can be done about `ran` when that is known.
    fn next(&self, ran: Result<String, Ended>, source: Source, id: &str) -> Result<(), String> {
        let Err(ended) = ran else {
            return Ok(());
        };
        let next = match ended.code {
            Some(Ended::NOT_SET_UP) if source.platform().page().is_some() => {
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
            t!("Turning Tor on")
        } else {
            t!("Turning Tor off")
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
