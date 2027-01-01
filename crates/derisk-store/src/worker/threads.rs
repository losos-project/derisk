//! The threads themselves, and the app's end of them.

mod catalogue;
mod checks;
mod computer;
mod developers;
mod guests;
mod icons;
mod install;
mod listing;
mod orders;
mod pages;
mod stores;
mod top_bar;
mod update;

use std::{cell::Cell, sync::Arc, time::Duration};

use crossbeam_channel::{Receiver, Sender, bounded};

use super::{Event, Order, Question, Wanted};
use crate::{
    appstream::Language,
    flatpak::{self, Flatpak, Stop, Stops},
    reviews,
    stores::Programs,
};
use checks::Checks;
use computer::Computer;
use icons::icon_loop;
use listing::Listing;
use orders::Orders;
use pages::Pages;
use stores::Asker;

/// The app's end of the threads. Dropping it ends the flatpaks they run,
/// and them at their next look at the channels.
pub(crate) struct Worker {
    orders: Sender<(Order, Stop)>,
    ordered: Stops,
    checks: Stops,
    icons: Sender<String>,
    wanted: Sender<Wanted>,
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
        let (icons, icons_rx) = bounded::<String>(256);
        let (wanted, wanted_rx) = bounded(32);
        let (events_tx, events) = bounded(512);
        let (ordered, checks) = (Stops::default(), Stops::default());
        let (stop, last, never) = (ordered.next(), ordered.last(), ordered.never());
        let checked = checks.clone();
        let (questions, questions_rx) = bounded(16);
        let (pictures, pictures_rx) = bounded(64);
        let asked = Stops::default();
        let computer = Computer::new(flatpak.clone(), asked.last());
        let stores = Asker {
            programs,
            computer: computer.clone(),
            events: events_tx.clone(),
            language: Language::from_env(),
            stops: asked.clone(),
        };
        let pages = Pages {
            flatpak: flatpak.clone(),
            computer: computer.clone(),
            stores: stores.clone(),
            fetch,
            events: events_tx.clone(),
            stop: asked.last(),
        };
        let spawned = std::thread::Builder::new()
            .name("derisk-store".into())
            .spawn(move || {
                let (asking, events) = (flatpak.clone(), events_tx.clone());
                let checks = Checks::new(asking, events, computer.clone(), checked);
                let (asking, events) = (flatpak.clone(), events_tx.clone());
                let listing = Listing::new(asking, events, computer.clone(), last);
                std::thread::scope(|scope| {
                    let (flatpak, events) = (&flatpak, &events_tx);
                    let themed = &stores.programs;
                    scope.spawn(move || {
                        let themed = themed.themed();
                        icon_loop(flatpak.as_ref(), &icons_rx, events, themed);
                    });
                    let (stores, pages) = (&stores, &pages);
                    scope.spawn(move || stores.load());
                    for _ in 0..Asker::THREADS {
                        scope.spawn(|| stores.answer(&questions_rx));
                        scope.spawn(|| stores.icons(&pictures_rx));
                        scope.spawn(|| pages.answer(&wanted_rx));
                    }
                    Orders {
                        flatpak: flatpak.as_ref(),
                        events,
                        computer,
                        has_catalogue: Cell::new(false),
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
            wanted,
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

    /// Asks for the icon in `file`, a path or a name of the icon theme's, or
    /// for that of the app with this ID, `SOURCE/ID`; false when the queue is
    /// full, and the app should ask again on a later frame.
    pub fn icon(&self, file: &str) -> bool {
        let of_a_store = file.contains('/') && !file.starts_with('/');
        let icons = if of_a_store {
            &self.pictures
        } else {
            &self.icons
        };
        icons.try_send(file.to_owned()).is_ok()
    }

    /// Asks for more of what an app's page shows; false when the queue is
    /// full, and the app should ask again on a later frame.
    pub fn want(&self, wanted: Wanted) -> bool {
        self.wanted.try_send(wanted).is_ok()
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
