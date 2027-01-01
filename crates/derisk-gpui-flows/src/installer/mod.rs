//! `derisk-gpui installer -- <backend...>`: the installer, as pages.
//!
//! The compositor under `derisk installer` starts this as an overlay over the
//! whole output. The pages, their order and what each decides are
//! [`derisk_installer::Installer`]'s; this draws them and moves the buttons'
//! presses to it.

mod disks;
mod log;
mod pages;
mod progress;
mod render;
mod run;
mod story;
#[cfg(test)]
mod tests;

use derisk_words::t;
use std::{sync::Arc, time::Duration};

use derisk_install::wifi::Wifi;
use derisk_installer::{Backend, Installer, Nav};
use derisk_scene::Flow;
use gpui::{Context, Entity, Subscription, UniformListScrollHandle, Window};

pub use run::run;

use derisk_gpui_wizard::{Field, NetworkView, Stage};
use log::Log;

/// The installer's root view.
pub struct InstallerView {
    state: Installer,
    stage: Stage,
    network: Entity<NetworkView>,
    pin: Field,
    pin_again: Field,
    note: Field,
    disks: UniformListScrollHandle,
    log: Log,
    keys: Option<Subscription>,
}

impl InstallerView {
    /// How often it looks for what the backend said.
    const TICK: Duration = Duration::from_millis(120);

    /// The installer talking to `backend`.
    pub fn new(backend: Backend, window: &mut Window, cx: &mut Context<Self>) -> Self {
        // Nothing to save Wi-Fi into: the live system forgets it, and the
        // installed one asks again on its first boot.
        let wifi = Arc::new(Wifi::start(false));
        let mut view = Self {
            state: Installer::new(backend, wifi.clone()),
            stage: Stage::new(Flow::Install),
            network: NetworkView::new(wifi, cx),
            pin: Field::new(t!("Choose it"), t!("At least 6 characters"), true, cx),
            pin_again: Field::new(t!("Type it again"), "", true, cx),
            note: Field::note(t!("What were you doing? (optional)"), 2, cx),
            disks: UniformListScrollHandle::new(),
            log: Log::default(),
            keys: None,
        };
        view.watch_keys(cx);
        Self::start_ticking(window, cx);
        window.set_window_title("derisk installer");
        view
    }

    /// Looks for the backend's news now and then, and redraws for it.
    fn start_ticking(window: &Window, cx: &mut Context<Self>) {
        cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor().timer(Self::TICK).await;
                if this
                    .update(cx, |this, cx| {
                        this.state.poll();
                        cx.notify();
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
    }

    /// What the typed fields say, put where the logic reads them.
    fn sync(&mut self, cx: &gpui::App) {
        self.state.pin.pin = self.pin.text(cx).to_owned();
        self.state.pin.again = self.pin_again.text(cx).to_owned();
        self.state.report.note = self.note.text(cx).to_owned();
    }

    fn press(&mut self, nav: Nav, cx: &mut Context<Self>) {
        self.sync(cx);
        self.state.press(nav);
        cx.notify();
    }
}
