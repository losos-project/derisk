//! Reading what flatpak knows: Flathub's catalogue, the installed apps and
//! their updates.

use std::sync::Arc;

use crossbeam_channel::Sender;

use super::{super::Event, Found, orders::run};
use crate::{
    appstream::{self, Language},
    catalog::Catalog,
    flatpak::{self, Flatpak, LIST, REMOTE, UPDATES},
    unfetched::Unfetched,
};

/// Fetches Flathub's catalogue, which any user may do without a password.
pub(super) fn refresh(flatpak: &dyn Flatpak, events: &Sender<Event>) -> Result<(), String> {
    let _ = events.send(Event::Doing("Fetching Flathub's catalogue".into()));
    run(flatpak, events, &["update", "--appstream", REMOTE])
        .map(drop)
        .map_err(|error| Unfetched::from(error).told())
}

/// Reads the catalogue when `catalogue` says to (fetching it first when
/// there is none yet), then the installed apps, then the updates,
/// sending each as it is known. Err only when the app has gone.
pub(super) fn load(
    flatpak: &dyn Flatpak,
    events: &Sender<Event>,
    language: &Language,
    found: &Found,
    catalogue: bool,
) -> Result<(), ()> {
    let send = |event| events.send(event).map_err(drop);
    if catalogue {
        read(flatpak, events, language, found)?;
    }
    let installed = flatpak
        .run(&LIST, &mut |_| {})
        .map(|out| flatpak::parse_installed(&out).collect())
        .unwrap_or_default();
    send(Event::Installed(installed))?;
    // Asking for updates needs the network; the page is usable before.
    let updates = flatpak.run(&UPDATES, &mut |_| {}).map(|out| {
        let mut ids: Vec<String> = out
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(str::to_owned)
            .collect();
        ids.dedup();
        ids
    });
    send(Event::Updates(updates))
}

/// Reads the catalogue, fetching it first when there is none, and sends it.
fn read(
    flatpak: &dyn Flatpak,
    events: &Sender<Event>,
    language: &Language,
    found: &Found,
) -> Result<(), ()> {
    let send = |event| events.send(event).map_err(drop);
    send(Event::Doing("Reading Flathub's catalogue".into()))?;
    let mut catalogue = read_catalogue(flatpak);
    if catalogue.is_err() {
        // Never fetched yet: a new computer, or a first boot offline.
        catalogue = refresh(flatpak, events).and_then(|()| read_catalogue(flatpak));
    }
    let catalog = catalogue.and_then(|(installation, bytes)| {
        let components = appstream::parse(bytes.as_slice(), language).map_err(|e| e.to_string())?;
        if let Ok(mut found) = found.lock() {
            *found = Some(installation);
        }
        Ok(Arc::new(Catalog::new(components)))
    });
    send(Event::Catalog(catalog))
}

/// The catalogue's bytes and the installation they are in: the first
/// installation that has one.
fn read_catalogue(flatpak: &dyn Flatpak) -> Result<(String, Vec<u8>), String> {
    let mut last = String::from("No installation has Flathub's catalogue");
    for installation in flatpak.installations() {
        for path in flatpak::catalogue_paths(&installation, REMOTE) {
            match flatpak.read(&path) {
                Ok(bytes) => return Ok((installation, bytes)),
                Err(error) => last = error,
            }
        }
    }
    Err(last)
}
