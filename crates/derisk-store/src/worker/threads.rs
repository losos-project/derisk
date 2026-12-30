//! The threads themselves, and the app's end of them.

mod catalogue;
mod checks;
mod icons;
mod install;
mod listing;
mod orders;
mod stores;
mod update;

use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

use crossbeam_channel::{Receiver, Sender, bounded};

use super::{Event, Order, Question};
use crate::{
    appstream::{self, Language},
    flatpak::{self, Flatpak, Stop, Stops},
    reviews,
    stores::Programs,
};
use checks::Checks;
use icons::icon_loop;
use listing::Listing;
use orders::Orders;
use stores::Asker;

/// The app's end of the threads. Dropping it ends the flatpaks they run,
/// and them at their next look at the channels.
pub(crate) struct Worker {
    orders: Sender<(Order, Stop)>,
    ordered: Stops,
    checks: Stops,
    icons: Sender<(String, u32)>,
    reviews: Sender<String>,
    asked: Stops,
    questions: Sender<Question>,
    pictures: Sender<String>,
    events: Receiver<Event>,
}

impl Worker {
    /// Starts the threads on this computer's flatpak.
    pub fn start() -> Worker {
        let flatpak = Arc::new(flatpak::Local::default());
        Self::start_with(flatpak, reviews::fetch, Arc::new(crate::stores::Local))
    }

    /// Starts the threads on `flatpak`, with reviews from `fetch` and other
    /// systems' apps from `programs`.
    pub fn start_with(
        flatpak: Arc<dyn Flatpak>,
        fetch: reviews::Fetch,
        programs: Arc<dyn Programs>,
    ) -> Worker {
        let (orders, orders_rx) = bounded(16);
        let (icons, icons_rx) = bounded::<(String, u32)>(256);
        let (reviews, reviews_rx) = bounded::<String>(16);
        let (events_tx, events) = bounded(512);
        let (ordered, checks) = (Stops::default(), Stops::default());
        let (stop, last, never) = (ordered.next(), ordered.last(), ordered.never());
        let checked = checks.clone();
        let (questions, questions_rx) = bounded(16);
        let (pictures, pictures_rx) = bounded(64);
        let stores = Asker {
            programs,
            events: events_tx.clone(),
            language: Language::from_env(),
            stops: Stops::default(),
        };
        let asked = stores.stops.clone();
        let spawned = std::thread::Builder::new()
            .name("derisk-store".into())
            .spawn(move || {
                let installation: Found = Mutex::new(None);
                let checks = Checks::new(flatpak.clone(), events_tx.clone(), checked);
                let listing = Listing::new(flatpak.clone(), events_tx.clone(), last);
                std::thread::scope(|scope| {
                    let (flatpak, events, installation) = (&flatpak, &events_tx, &installation);
                    scope.spawn(move || {
                        icon_loop(flatpak.as_ref(), &icons_rx, events, installation);
                    });
                    scope.spawn(move || reviews_loop(&reviews_rx, events, fetch));
                    let stores = &stores;
                    scope.spawn(move || stores.load());
                    for _ in 0..Asker::THREADS {
                        scope.spawn(|| stores.answer(&questions_rx));
                        scope.spawn(|| stores.icons(&pictures_rx));
                    }
                    Orders {
                        flatpak: flatpak.as_ref(),
                        events,
                        found: installation,
                        checks,
                        listing,
                        stores: stores.clone(),
                        language: Language::from_env(),
                        stop,
                        never,
                    }
                    .carry_out(&orders_rx);
                });
            });
        if let Err(error) = spawned {
            tracing::error!(%error, "cannot start the store's thread");
        }
        Worker {
            orders,
            ordered,
            checks,
            icons,
            reviews,
            asked,
            questions,
            pictures,
            events,
        }
    }

    /// Hands `order` over; false when the threads have gone or are full.
    pub fn send(&self, order: Order) -> bool {
        self.orders.try_send((order, self.ordered.next())).is_ok()
    }

    /// Calls off every order given so far, the first load included.
    pub fn cancel(&self) {
        self.ordered.stop();
    }

    /// Asks for the icon `file`, cached at `size`, or for that of the app
    /// with this ID, `SOURCE/ID`; false when the queue is full, and the app
    /// should ask again on a later frame.
    pub fn icon(&self, file: &str, size: u32) -> bool {
        if file.contains('/') {
            return self.pictures.try_send(file.to_owned()).is_ok();
        }
        self.icons.try_send((file.to_owned(), size)).is_ok()
    }

    /// Asks for app `id`'s ratings and reviews; false when the queue is
    /// full, and the app should ask again on a later frame.
    pub fn reviews(&self, id: &str) -> bool {
        self.reviews.try_send(id.to_owned()).is_ok()
    }

    /// Asks another system's store; false when the queue is full.
    pub fn ask(&self, question: Question) -> bool {
        self.questions.try_send(question).is_ok()
    }

    /// Whatever the threads have said since the last call.
    pub fn events(&self) -> impl Iterator<Item = Event> + '_ {
        self.events.try_iter()
    }
}

impl Drop for Worker {
    /// A flatpak outlives the app that started it, so each is ended first:
    /// nobody would see an install go on, or could stop it. A removal is
    /// waited for.
    fn drop(&mut self) {
        self.ordered.close();
        self.checks.close();
        self.asked.close();
        for stops in [&self.ordered, &self.checks, &self.asked] {
            stops.ended(PATIENCE);
        }
    }
}

/// How long the app may stay for flatpak to end, longer than one that has
/// to be killed takes.
const PATIENCE: Duration = Duration::from_secs(6);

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
