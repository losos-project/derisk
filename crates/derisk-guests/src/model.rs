//! What an app knows of its system and does with it, whichever toolkit draws
//! it: the state, the apps, the page shown and the orders under way.

use std::time::Duration;

use crate::{Act, Guest, GuestApp, State, Status};

#[cfg(not(target_arch = "wasm32"))]
use crate::worker::{Event, Order, Worker};

/// The page shown.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Page {
    /// The system, and the apps the person installed.
    #[default]
    Home,
    /// Every app, with a search field.
    Apps,
}

/// An app's state and the thread that asks its system's program.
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
    /// The page shown.
    pub page: Page,
    /// The Apps page's search text.
    pub search: String,
    /// What the thread is doing for the person, while it is.
    pub busy: Option<String>,
    /// How the last order ended.
    pub said: Option<Result<String, String>>,
    /// Whether the setup was started from here already: the first time the
    /// app sees a system that was never set up it sets it up, and only once.
    #[cfg(not(target_arch = "wasm32"))]
    asked_setup: bool,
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
            unavailable: Some(format!(
                "{} runs in a virtual machine on the computer itself, which this demo in a \
                 browser does not have.",
                guest.name()
            )),
            apps: Vec::new(),
            page: Page::Home,
            search: String::new(),
            busy: None,
            said: None,
            #[cfg(not(target_arch = "wasm32"))]
            asked_setup: false,
        }
    }

    /// How soon to look again: the setup's progress moves every second,
    /// otherwise the state changes at most as often as the thread reads it.
    #[must_use]
    pub fn refresh_after(&self) -> Duration {
        let busy = self.status.state == State::SettingUp || self.busy.is_some();
        Duration::from_millis(if busy { 250 } else { 1000 })
    }

    /// Takes in what the thread has said since the last call, and sets up a
    /// system that never was. Whether the list of apps was replaced, so the
    /// icons drawn for the old one are out of date.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn receive(&mut self) -> bool {
        let events: Vec<Event> = self.worker.events().collect();
        let mut replaced = false;
        for event in events {
            match event {
                Event::Status(status) => {
                    self.unavailable = None;
                    self.guest = self.guest.that_runs(&status);
                    self.status = status;
                }
                Event::Unavailable(why) => self.unavailable = Some(why),
                Event::Apps(apps) => {
                    replaced = true;
                    self.apps = apps;
                }
                Event::Done(done) => {
                    self.busy = None;
                    self.said = Some(done);
                }
            }
        }
        if self.status.state == State::New && !self.asked_setup {
            self.asked_setup = true;
            self.act(Act::SetUp);
        }
        replaced
    }

    /// Takes in what the thread has said: nothing in a browser.
    #[cfg(target_arch = "wasm32")]
    pub fn receive(&mut self) -> bool {
        false
    }

    /// Asks the system to do `act`.
    pub fn act(&mut self, act: Act) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            // A question that is cancelled is not asked again by itself.
            self.asked_setup |= act == Act::Choose;
            self.order(act.doing(self.guest), Order::Act(act));
        }
        #[cfg(target_arch = "wasm32")]
        let _ = act;
    }

    /// Opens `app` in a window of its own.
    pub fn open(&mut self, app: &GuestApp) {
        #[cfg(not(target_arch = "wasm32"))]
        self.order(format!("Opening {}", app.name), Order::Open(app.id.clone()));
        #[cfg(target_arch = "wasm32")]
        let _ = app;
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn order(&mut self, doing: String, order: Order) {
        if self.worker.send(order) {
            self.busy = Some(doing);
            self.said = None;
        } else {
            self.said = Some(Err(format!("{} is not answering", self.guest.name())));
        }
    }
}
