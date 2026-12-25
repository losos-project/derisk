//! The threads themselves, and the app's end of them.

mod catalogue;
mod checks;
mod icons;
mod install;
mod orders;
mod update;

use std::sync::{Arc, Mutex};

use crossbeam_channel::{Receiver, Sender, bounded};

use super::{Event, Order};
use crate::{
    appstream::{self, Language},
    flatpak::{self, Flatpak},
    reviews,
};
use checks::Checks;
use icons::icon_loop;
use orders::Orders;

/// The app's end of the threads. Dropping it ends them at their next look
/// at the channels.
pub(crate) struct Worker {
    orders: Sender<Order>,
    icons: Sender<(String, u32)>,
    reviews: Sender<String>,
    events: Receiver<Event>,
}

impl Worker {
    /// Starts the threads on this computer's flatpak.
    pub fn start() -> Worker {
        Self::start_with(Arc::new(flatpak::Local::default()), reviews::fetch)
    }

    /// Starts the threads on `flatpak`, with reviews from `fetch`.
    pub fn start_with(flatpak: Arc<dyn Flatpak>, fetch: reviews::Fetch) -> Worker {
        let (orders, orders_rx) = bounded(16);
        let (icons, icons_rx) = bounded::<(String, u32)>(256);
        let (reviews, reviews_rx) = bounded::<String>(16);
        let (events_tx, events) = bounded(512);
        let spawned = std::thread::Builder::new()
            .name("derisk-store".into())
            .spawn(move || {
                let installation: Found = Mutex::new(None);
                let checks = Checks::new(flatpak.clone(), events_tx.clone());
                std::thread::scope(|scope| {
                    let (flatpak, events, installation) = (&flatpak, &events_tx, &installation);
                    scope.spawn(move || {
                        icon_loop(flatpak.as_ref(), &icons_rx, events, installation)
                    });
                    scope.spawn(move || reviews_loop(&reviews_rx, events, fetch));
                    Orders {
                        flatpak: flatpak.as_ref(),
                        events,
                        found: installation,
                        checks,
                        language: Language::from_env(),
                    }
                    .carry_out(&orders_rx);
                });
            });
        if let Err(error) = spawned {
            tracing::error!(%error, "cannot start the store's thread");
        }
        Worker {
            orders,
            icons,
            reviews,
            events,
        }
    }

    /// Hands `order` over; false when the threads have gone or are full.
    pub fn send(&self, order: Order) -> bool {
        self.orders.try_send(order).is_ok()
    }

    /// Asks for the icon `file`, cached at `size`; false when the queue is
    /// full, and the app should ask again on a later frame.
    pub fn icon(&self, file: &str, size: u32) -> bool {
        self.icons.try_send((file.to_owned(), size)).is_ok()
    }

    /// Asks for app `id`'s ratings and reviews; false when the queue is
    /// full, and the app should ask again on a later frame.
    pub fn reviews(&self, id: &str) -> bool {
        self.reviews.try_send(id.to_owned()).is_ok()
    }

    /// Whatever the threads have said since the last call.
    pub fn events(&self) -> impl Iterator<Item = Event> + '_ {
        self.events.try_iter()
    }
}

/// Fetches the ratings and reviews asked for, one app at a time.
fn reviews_loop(ids: &Receiver<String>, events: &Sender<Event>, fetch: reviews::Fetch) {
    let locale = reviews::locale(&appstream::session_locale());
    while let Ok(id) = ids.recv() {
        let reviews = fetch(&id, &locale);
        if let Err(error) = &reviews {
            tracing::warn!(%id, %error, "cannot read the app's reviews");
        }
        if events.send(Event::Reviews { id, reviews }).is_err() {
            return;
        }
    }
}

/// The installation the catalogue was found in, which its icons sit beside.
type Found = Mutex<Option<String>>;
