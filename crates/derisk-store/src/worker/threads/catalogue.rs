//! Fetching and reading Flathub's catalogue.

use std::sync::Arc;

use super::{super::Event, orders::Orders};
use crate::{
    appstream,
    catalog::Catalog,
    flatpak::{self, REMOTE},
    trial::Trials,
    unfetched::Unfetched,
};

impl Orders<'_> {
    /// Fetches Flathub's catalogue, which any user may do without a password.
    fn fetch(&self) -> Result<(), String> {
        self.stoppable("Fetching Flathub's catalogue");
        self.flatpak(&["update", "--appstream", REMOTE])
            .map(drop)
            .map_err(|error| self.unfetched(error).told())
    }

    /// Why the catalogue could not be fetched. flatpak says the same of a
    /// remote that is switched off or whose key is wrong as of no network,
    /// so listing the remote is asked, which tells them apart.
    fn unfetched(&self, error: String) -> Unfetched {
        if self.stop.asked() {
            return Unfetched::Failed("Fetching it was cancelled.".into());
        }
        if !Unfetched::hides_why(&error) {
            return Unfetched::from(error);
        }
        let list = ["remote-ls", REMOTE, "--app", "--columns=application"];
        match self.flatpak.run(&list, &self.stop, &mut |_| {}) {
            Ok(_) => Unfetched::Failed(error),
            Err(why) => Unfetched::from(why),
        }
    }

    /// Reads the catalogue and sends it, or why there is none. Only when
    /// no installation has one that can be read is it fetched: a new
    /// computer, a first boot offline, or a file cut short.
    pub(super) fn first(&self) {
        self.doing("Reading Flathub's catalogue");
        let catalog = self
            .read()
            .or_else(|_| self.fetch().and_then(|()| self.read()));
        self.tell(Event::Catalog(catalog));
    }

    /// Fetches the catalogue anew, once, and sends what is then there to
    /// read. When it cannot be fetched the one already read stays.
    pub(super) fn refresh(&self) -> Result<String, String> {
        let fetched = self.fetch();
        if fetched.is_err() && self.has_catalogue() {
            return fetched.map(|()| String::new());
        }
        self.doing("Reading Flathub's catalogue");
        let catalog = self
            .read()
            .map_err(|error| fetched.clone().err().unwrap_or(error));
        let done = match &catalog {
            Ok(_) => fetched.map(|()| "Flathub's catalogue is up to date".into()),
            Err(error) => Err(error.clone()),
        };
        self.tell(Event::Catalog(catalog));
        done
    }

    /// Whether a catalogue has been read.
    pub(super) fn has_catalogue(&self) -> bool {
        self.found.lock().is_ok_and(|found| found.is_some())
    }

    /// The first catalogue that can be read, in the order installations and
    /// their files are looked in, or why the first of them cannot be.
    fn read(&self) -> Result<Arc<Catalog>, String> {
        let mut missing = String::from("No installation has Flathub's catalogue");
        let mut damaged = None;
        for installation in self.flatpak.installations() {
            for path in flatpak::catalogue_paths(&installation, REMOTE) {
                let bytes = match self.flatpak.read(&path) {
                    Ok(bytes) => bytes,
                    Err(error) => {
                        missing = error;
                        continue;
                    }
                };
                match self.parse(&bytes) {
                    Ok(catalog) => {
                        if let Ok(mut found) = self.found.lock() {
                            *found = Some(installation);
                        }
                        return Ok(Arc::new(catalog));
                    }
                    Err(error) => {
                        tracing::warn!(%path, %error, "cannot read Flathub's catalogue");
                        damaged.get_or_insert(format!("{path}: {error}"));
                    }
                }
            }
        }
        Err(damaged.unwrap_or(missing))
    }

    /// The catalogue in `bytes`, which has at least one app in it.
    fn parse(&self, bytes: &[u8]) -> Result<Catalog, String> {
        let components = appstream::parse(bytes, &self.language).map_err(|e| e.to_string())?;
        let catalog = Catalog::new(components);
        if catalog.apps().is_empty() {
            return Err("there is no app in it".into());
        }
        Ok(catalog.with_trials(self.trials()))
    }

    /// What came of testing the apps, where flatpak has it.
    fn trials(&self) -> Option<Trials> {
        let installations = self.flatpak.installations();
        let mut paths = installations.iter().map(|at| Trials::path(at, "linux"));
        let bytes = paths.find_map(|path| self.flatpak.read(&path).ok())?;
        Trials::parse(&bytes)
            .inspect_err(|error| tracing::warn!(%error, "cannot read the apps' test results"))
            .ok()
    }
}
