//! What the app knows of one system and does with it, whichever toolkit draws
//! it: the state, the apps and the orders under way.

use derisk_words::t;
use std::time::Duration;

use crate::{Act, Guest, GuestApp, State, Status};

#[cfg(not(target_arch = "wasm32"))]
use crate::worker::{Event, Order, Worker};

/// A system's page and the thread that asks its program.
pub struct GuestModel {
    /// The system.
    pub guest: Guest,
    #[cfg(not(target_arch = "wasm32"))]
    worker: Worker,
    /// Its state as last read.
    pub status: Status,
    /// Why its program cannot be asked, while it cannot.
    pub unavailable: Option<String>,
    /// Every app it has, the person's first.
    pub apps: Vec<GuestApp>,
    /// What its apps are searched for.
    pub search: String,
    /// What the thread is doing for the person, while it is.
    pub busy: Option<String>,
    /// How the last order ended.
    pub said: Option<Result<String, String>>,
    /// The person wants what [`Status::question`] is about.
    asks: bool,
}

impl std::fmt::Debug for GuestModel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GuestModel")
            .field("guest", &self.guest)
            .field("status", &self.status)
            .field("apps", &self.apps.len())
            .finish_non_exhaustive()
    }
}

impl GuestModel {
    /// Starts asking `guest`'s program about it.
    #[must_use]
    pub fn new(guest: Guest) -> Self {
        Self {
            guest,
            #[cfg(not(target_arch = "wasm32"))]
            worker: Worker::start(guest),
            status: Status::default(),
            #[cfg(not(target_arch = "wasm32"))]
            unavailable: None,
            #[cfg(target_arch = "wasm32")]
            unavailable: Some(t!(
                "%{name} runs in a virtual machine on the computer itself, which this demo in a \
                 browser does not have.",
                name = guest.name()
            )),
            apps: Vec::new(),
            search: String::new(),
            busy: None,
            said: None,
            asks: false,
        }
    }

    /// How soon to look again: the setup's progress moves every second,
    /// otherwise the state changes at most as often as the thread reads it.
    #[must_use]
    pub fn refresh_after(&self) -> Duration {
        let busy = self.status.state == State::SettingUp || self.busy.is_some();
        Duration::from_millis(if busy { 250 } else { 1000 })
    }

    /// Whether the program has answered, or cannot.
    #[must_use]
    pub fn has_answered(&self) -> bool {
        self.unavailable.is_some() || self.status.state != State::Unknown
    }

    /// Tells the thread whether the page is on screen: it asks about the
    /// others less often.
    pub fn show(&self, shown: bool) {
        #[cfg(not(target_arch = "wasm32"))]
        self.worker.send(Order::Show(shown));
        #[cfg(target_arch = "wasm32")]
        let _ = shown;
    }

    /// Takes in what the thread has said since the last call.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn receive(&mut self) {
        let events: Vec<Event> = self.worker.events().collect();
        for event in events {
            match event {
                Event::Status(status) => {
                    self.unavailable = None;
                    self.guest = self.guest.that_runs(&status);
                    self.status = status;
                }
                Event::Unavailable(why) => self.unavailable = Some(why),
                Event::Apps(apps) => self.apps = apps,
                Event::Done(done) => {
                    self.busy = None;
                    self.said = Some(done);
                }
            }
        }
    }

    /// Takes in what the thread has said: nothing in a browser.
    #[cfg(target_arch = "wasm32")]
    pub fn receive(&mut self) {}

    /// Asks the system to do `act`, or the person what has to be known first.
    pub fn act(&mut self, act: Act) {
        self.asks = self.asks_before(act);
        if self.asks {
            self.said = None;
            return;
        }
        #[cfg(not(target_arch = "wasm32"))]
        self.order(act.doing(self.guest), Order::Act(act));
        #[cfg(target_arch = "wasm32")]
        let _ = act;
    }

    /// Whether the person wants something the page has to ask about first.
    pub(crate) const fn asks(&self) -> bool {
        self.asks
    }

    /// Asks no longer: the person answered.
    pub(crate) const fn settle(&mut self) {
        self.asks = false;
    }

    /// Opens `app` in a window of its own.
    pub fn open(&mut self, app: &GuestApp) {
        #[cfg(not(target_arch = "wasm32"))]
        self.order(
            t!("Opening %{name}", name = app.name),
            Order::Open(app.id.clone()),
        );
        #[cfg(target_arch = "wasm32")]
        let _ = app;
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn order(&mut self, doing: String, order: Order) {
        if self.worker.send(order) {
            self.busy = Some(doing);
            self.said = None;
        } else {
            self.said = Some(Err(t!(
                "%{name} is not answering",
                name = self.guest.name()
            )));
        }
    }
}
