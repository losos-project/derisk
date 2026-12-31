//! Listing the installed apps, after each order and a while after one that
//! was cancelled.

use std::{
    sync::{Arc, Mutex, PoisonError},
    time::{Duration, Instant},
};

use crossbeam_channel::Sender;

use super::{super::Event, computer::Computer};
use crate::flatpak::{self, Flatpak, Installed, LIST, Stop};

/// How long after a cancelled order the apps are listed again, each time
/// after the one before.
const LATER: [u64; 6] = [1, 2, 4, 8, 16, 30];

/// What lists the installed apps.
#[derive(Clone)]
pub(super) struct Listing {
    flatpak: Arc<dyn Flatpak>,
    events: Sender<Event>,
    computer: Computer,
    stop: Stop,
    /// Held from listing to sending, so the newest list is sent last.
    turn: Arc<Mutex<()>>,
}

impl Listing {
    /// One that `stop` ends.
    pub(super) fn new(
        flatpak: Arc<dyn Flatpak>,
        events: Sender<Event>,
        computer: Computer,
        stop: Stop,
    ) -> Self {
        Self {
            flatpak,
            events,
            computer,
            stop,
            turn: Arc::default(),
        }
    }

    /// Lists the installed apps and sends them, or why flatpak could not.
    /// Returns what flatpak printed.
    pub(super) fn send(&self) -> Result<String, String> {
        let _turn = self.turn.lock().unwrap_or_else(PoisonError::into_inner);
        let printed = self.flatpak.run(&LIST, &self.stop, &mut |_| {});
        let installed = printed.clone();
        let _ = self.events.send(Event::Installed(
            installed.map(|out| self.named(flatpak::parse_installed(&out))),
        ));
        printed
    }

    /// `apps`, each with the name and icon it has in the desktop's menu.
    fn named(&self, apps: impl Iterator<Item = Installed>) -> Vec<Installed> {
        let setup = self.computer.setup().unwrap_or_default();
        let named = |mut app: Installed| {
            let menu = setup
                .exports(&app.installation)
                .find_map(|exports| self.flatpak.exported(&exports, &app.id));
            if let Some(menu) = menu {
                app.name = menu.name;
                app.icon = menu.icon;
                if !menu.summary.is_empty() {
                    app.summary = menu.summary;
                }
            }
            app
        };
        apps.map(named).collect()
    }

    /// Lists them again for a while, until something differs from `before`
    /// or `stop` is asked. Ending flatpak does not end its system helper,
    /// which finishes putting an app in place once it has begun.
    pub(super) fn send_later(&self, before: Result<String, String>, stop: Stop) {
        let listing = self.clone();
        let spawned = std::thread::Builder::new()
            .name("derisk-store-later".into())
            .spawn(move || {
                for wait in LATER.map(Duration::from_secs) {
                    let since = Instant::now();
                    while since.elapsed() < wait {
                        if stop.asked() {
                            return;
                        }
                        std::thread::sleep(Duration::from_millis(100));
                    }
                    if listing.send() != before {
                        return;
                    }
                }
            });
        if let Err(error) = spawned {
            tracing::error!(%error, "cannot list the installed apps again");
        }
    }
}
