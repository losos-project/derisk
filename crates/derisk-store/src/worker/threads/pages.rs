//! What an app's page shows beyond the catalogue: its reviews, what flatpak
//! knows of it, and its screenshots.

use std::sync::Arc;

use crossbeam_channel::{Receiver, Sender};

use super::{
    super::{Event, Wanted},
    icons,
    stores::Asker,
};
use crate::{
    Facts, Source, appstream,
    flatpak::{Flatpak, REMOTE, Stop},
    reviews,
};

/// What gets them, on threads of its own.
pub(super) struct Pages {
    pub(super) flatpak: Arc<dyn Flatpak>,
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
                Wanted::Facts(whole) => {
                    let facts = self.facts(&whole);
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
            };
            if self.events.send(event).is_err() {
                return;
            }
        }
    }

    /// What Flathub's repository says of the app whose whole ref is `whole`.
    fn facts(&self, whole: &str) -> Result<Facts, String> {
        let ask = |more: &[&str]| {
            let mut args = vec!["remote-info", "--system"];
            args.extend(more);
            args.extend([REMOTE, whole]);
            self.flatpak.run(&args, &self.stop, &mut |_| {})
        };
        let info = ask(&[])?;
        Ok(Facts::parse(&info, &ask(&["--show-metadata"])?))
    }

    /// Another system's store is asked the way the person chose for it.
    fn screenshot(&self, source: Option<Source>, address: &str) -> Option<image::RgbaImage> {
        let bytes = match source {
            Some(source) => self.stores.screenshot(source, address),
            None => self.flatpak.fetch(address),
        };
        let bytes = bytes
            .inspect_err(|error| tracing::warn!(%address, %error, "cannot get a screenshot"))
            .ok()?;
        icons::decode(&bytes, Self::EDGE)
    }
}
