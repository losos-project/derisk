//! Reading what flatpak knows: Flathub's catalogue, the installed apps and
//! their updates.

use std::sync::Arc;

use super::{super::Event, orders::Orders};
use crate::{
    appstream,
    catalog::Catalog,
    flatpak::{self, LIST, REMOTE, UPDATES},
    unfetched::Unfetched,
};

impl Orders<'_> {
    /// Fetches Flathub's catalogue, which any user may do without a password.
    fn fetch(&self) -> Result<(), String> {
        self.doing("Fetching Flathub's catalogue");
        self.flatpak(&["update", "--appstream", REMOTE])
            .map(drop)
            .map_err(|error| Unfetched::from(error).told())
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
        Ok(catalog)
    }

    /// Lists the installed apps, then their updates, sending each as it is
    /// known.
    pub(super) fn list(&self) {
        let installed = self
            .flatpak
            .run(&LIST, &mut |_| {})
            .map(|out| flatpak::parse_installed(&out).collect())
            .unwrap_or_default();
        self.tell(Event::Installed(installed));
        // Asking for updates needs the network; the page is usable before.
        let updates = self.flatpak.run(&UPDATES, &mut |_| {}).map(|out| {
            let mut ids: Vec<String> = out
                .lines()
                .map(str::trim)
                .filter(|l| !l.is_empty())
                .map(str::to_owned)
                .collect();
            ids.dedup();
            ids
        });
        self.tell(Event::Updates(updates));
    }
}
