//! What the Android app knows and does, whichever toolkit draws it: the
//! Pixel's state, its apps, the page shown and the orders under way.

use std::time::Duration;

use crate::{Act, AndroidApp, State, Status};

#[cfg(not(target_arch = "wasm32"))]
use crate::worker::{Event, Order, Worker};

/// What the Pixel is, as `android-app-support` makes it.
pub const DEVICE: &str = "Pixel 10 Pro";
/// The Pixel's system.
pub const SYSTEM: &str = "Android 17 with Google Play";

/// The page shown.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Page {
    /// The Pixel and the apps the person installed.
    #[default]
    Home,
    /// Every app on the Pixel, with a search field.
    Apps,
}

/// The Android app's state and the thread that asks `android-app-support`.
pub struct AndroidModel {
    #[cfg(not(target_arch = "wasm32"))]
    worker: Worker,
    /// The Pixel's state as last read.
    pub status: Status,
    /// Why `android-app-support` cannot be asked, while it cannot.
    pub unavailable: Option<String>,
    /// Every app on the Pixel, the person's first.
    pub apps: Vec<AndroidApp>,
    /// The page shown.
    pub page: Page,
    /// The Apps page's search text.
    pub search: String,
    /// What the thread is doing for the person, while it is.
    pub busy: Option<String>,
    /// How the last order ended.
    pub said: Option<Result<String, String>>,
    /// Whether the setup was started from here already: the first time the
    /// app sees a Pixel that was never set up it sets it up, and only once.
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    pub asked_setup: bool,
}

impl std::fmt::Debug for AndroidModel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AndroidModel")
            .field("status", &self.status)
            .field("apps", &self.apps.len())
            .finish_non_exhaustive()
    }
}

impl Default for AndroidModel {
    fn default() -> Self {
        Self::new()
    }
}

impl AndroidModel {
    /// Starts asking `android-app-support` about the Pixel.
    #[must_use]
    pub fn new() -> Self {
        Self {
            #[cfg(not(target_arch = "wasm32"))]
            worker: Worker::start(crate::data_dir()),
            status: Status::default(),
            #[cfg(not(target_arch = "wasm32"))]
            unavailable: None,
            #[cfg(target_arch = "wasm32")]
            unavailable: Some(
                "Android runs in a virtual Pixel on the computer itself, which this demo in a \
                 browser does not have."
                    .into(),
            ),
            apps: Vec::new(),
            page: Page::Home,
            search: String::new(),
            busy: None,
            said: None,
            asked_setup: false,
        }
    }

    /// Opens on the Apps page, as the desktop entry's Apps action does.
    #[must_use]
    pub fn on_apps() -> Self {
        Self {
            page: Page::Apps,
            ..Self::new()
        }
    }

    /// How soon to look again: the setup's progress moves every second,
    /// otherwise the state changes at most as often as the thread reads it.
    #[must_use]
    pub fn refresh_after(&self) -> Duration {
        let busy = self.status.state == State::SettingUp || self.busy.is_some();
        Duration::from_millis(if busy { 250 } else { 1000 })
    }

    /// Takes in what the thread has said since the last call, and sets a
    /// Pixel that was never made up. Whether the list of apps was replaced,
    /// so the icons drawn for the old one are out of date.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn receive(&mut self) -> bool {
        let events: Vec<Event> = self.worker.events().collect();
        let mut replaced = false;
        for event in events {
            match event {
                Event::Status(status) => {
                    self.unavailable = None;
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

    /// Asks the Pixel to do `act`.
    pub fn act(&mut self, act: Act) {
        #[cfg(not(target_arch = "wasm32"))]
        self.order(
            act.doing().into(),
            match act {
                Act::SetUp => Order::SetUp,
                Act::Start => Order::Start,
                Act::Stop => Order::Stop,
                Act::Phone => Order::Phone,
            },
        );
        #[cfg(target_arch = "wasm32")]
        let _ = act;
    }

    /// Opens `app` in a window of its own.
    pub fn open(&mut self, app: &AndroidApp) {
        #[cfg(not(target_arch = "wasm32"))]
        self.order(
            format!("Opening {}", app.name),
            Order::Open(app.package.clone()),
        );
        #[cfg(target_arch = "wasm32")]
        let _ = app;
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn order(&mut self, doing: String, order: Order) {
        if self.worker.send(order) {
            self.busy = Some(doing);
            self.said = None;
        } else {
            self.said = Some(Err("The Android thread is not answering".into()));
        }
    }
}
