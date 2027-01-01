//! What an app's page shows beyond the catalogue: its reviews, what flatpak
//! knows of it, and its screenshots.

use derisk_words::t;
use std::sync::Arc;

use crossbeam_channel::{Receiver, Sender};

use super::{
    super::{Event, Wanted},
    computer::Computer,
    icons,
    stores::Asker,
};
use crate::{
    Facts, Remote, Source, appstream,
    flatpak::{Flatpak, Stop},
    reviews,
};

/// What gets them, on threads of its own.
pub(super) struct Pages {
    pub(super) flatpak: Arc<dyn Flatpak>,
    pub(super) computer: Computer,
    pub(super) stores: Asker,
    pub(super) fetch: reviews::Fetch,
    pub(super) events: Sender<Event>,
    /// What ends the flatpaks it runs.
    pub(super) stop: Stop,
}

impl Pages {
    /// The longest edge a screenshot is kept at, in pixels.
    const EDGE: u32 = 1280;

    /// Gets what is `wanted` until the app has gone.
    pub(super) fn answer(&self, wanted: &Receiver<Wanted>) {
        let locale = reviews::locale(&appstream::session_locale());
        while let Ok(wanted) = wanted.recv() {
            let event = match wanted {
                Wanted::Reviews(id) => {
                    let reviews = (self.fetch)(&id, &locale);
                    if let Err(error) = &reviews {
                        tracing::warn!(%id, %error, "cannot read the app's reviews");
                    }
                    Event::Reviews { id, reviews }
                }
                Wanted::Facts(remote, whole) => {
                    let facts = self.facts(&remote, &whole);
                    if let Err(error) = &facts {
                        tracing::warn!(%whole, %error, "cannot read the app's size");
                    }
                    let facts = facts.ok();
                    Event::Facts { whole, facts }
                }
                Wanted::Screenshot(source, file) => {
                    let image = self.screenshot(source, &file);
                    Event::Icon { file, image }
                }
                Wanted::Developer(id, lead) => {
                    let found = self.stores.developer(&lead);
                    Event::Developer { id, found }
                }
                Wanted::Picture(file) => {
                    let image = self.stores.picture(&file);
                    let image = image
                        .inspect_err(|error| tracing::warn!(%file, %error, "cannot get a picture"))
                        .ok();
                    Event::Icon { file, image }
                }
            };
            if self.events.send(event).is_err() {
                return;
            }
        }
    }

    /// What `remote` says of the app whose whole ref is `whole`.
    fn facts(&self, remote: &Remote, whole: &str) -> Result<Facts, String> {
        let ask = |more: &[&str]| {
            let mut args = vec!["remote-info", remote.flag()];
            args.extend(more);
            args.extend([&remote.name, whole]);
            self.flatpak.run(&args, &self.stop, &mut |_| {})
        };
        let info = ask(&[])?;
        Ok(Facts::parse(&info, &ask(&["--show-metadata"])?))
    }

    /// Another system's store is asked the way the person chose for it. A
    /// remote's own server has those of its catalogue, and nothing that
    /// one says makes the store ask any other.
    fn screenshot(&self, source: Option<Source>, address: &str) -> Option<image::RgbaImage> {
        let bytes = match source {
            Some(source) => self.stores.screenshot(source, address),
            None if self.is_a_remotes(address) => self.flatpak.fetch(address),
            None => Err(t!("It is not on the remote's own server").into()),
        };
        let bytes = bytes
            .inspect_err(|error| tracing::warn!(%address, %error, "cannot get a screenshot"))
            .ok()?;
        icons::decode(&bytes, Self::EDGE)
    }

    /// Whether `address` is on the server of one of the remotes.
    fn is_a_remotes(&self, address: &str) -> bool {
        let setup = self.computer.setup().unwrap_or_default();
        setup.remotes().iter().any(|remote| remote.serves(address))
    }
}
