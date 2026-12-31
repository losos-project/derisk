//! Carrying out the orders for other systems' apps.

use std::path::Path;

use super::{super::Event, orders::Orders};
use crate::{
    Next, Package, Source,
    flatpak::Stop,
    package::PACKAGES,
    stores::{CATALOGUES, Ended},
};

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

    /// Hands the package at `path` to the system it is for. A setup takes up
    /// to an hour, so nothing waits for that: notifications tell the rest.
    /// Closing the store stops neither.
    pub(super) fn package(&self, path: &Path, package: &Package) -> Result<String, String> {
        let file = path.to_string_lossy();
        let args = ["install", &file];
        if package.setup.is_some() {
            self.start(PACKAGES, &args)?;
        } else {
            self.doing(&format!("Handing {} to {}", package.name, package.system));
            let ran = self.program(PACKAGES, &args, &self.stop);
            ran.map_err(|ended| ended.why)?;
        }
        Ok(package.done())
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
