//! The other systems, below the drives: a click opens one's files, and starts
//! it if it is off.

use derisk_words::t;
use std::time::Duration;

use derisk_files::SystemFiles;
use derisk_guests::Guest;
use gpui::{AnyElement, Context, IntoElement, ParentElement, StatefulInteractiveElement as _};

use super::Files;
use derisk_gpui_kit::frame::Frame;

impl Files {
    /// Looks for systems that were set up or removed for as long as the
    /// window is open. Each is asked, so not often.
    pub(super) fn watch_systems(cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                let found = async { SystemFiles::found() };
                let found = cx.background_executor().spawn(found).await;
                let live = this.update(cx, |this, cx| {
                    if found != this.app.systems {
                        this.app.systems = found;
                        cx.notify();
                    }
                });
                if live.is_err() {
                    break;
                }
                cx.background_executor().timer(Duration::from_mins(1)).await;
            }
        })
        .detach();
    }

    /// One entry of the sidebar for each.
    pub(super) fn systems(&self, phone: bool, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let cwd = self.app.browser.as_ref().map(|b| b.cwd().to_owned());
        let entries = self.app.systems.iter().enumerate().map(|(index, system)| {
            let is_open = cwd.as_ref().is_some_and(|cwd| system.holds(cwd));
            let target = system.clone();
            Frame::nav_item(cx, ("system", index), is_open)
                .on_click(cx.listener(move |this, _, _, cx| this.open_system(target.clone(), cx)))
                .child(self.system_icon(system, cx))
                .child(Self::named(system.name(), phone))
                .into_any_element()
        });
        entries.collect()
    }

    /// The system's logo, as Compatibility has it. The entries that are no
    /// system have a symbolic icon.
    fn system_icon(&self, system: &SystemFiles, cx: &Context<Self>) -> AnyElement {
        Guest::called(system.key())
            .and_then(|guest| self.glyphs.picture(guest.icon(), 16.0))
            .unwrap_or_else(|| self.symbol(system.icon(), cx))
    }

    /// Opens the files of `system` off the window's thread, as it may have to
    /// start first, and then goes to them.
    fn open_system(&mut self, system: SystemFiles, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.app.error = None;
        self.app.status = Some(t!("Opening %{name}…", name = system.name()));
        self.busy = true;
        cx.spawn(async move |this, cx| {
            let asked = system.clone();
            let done = async move { asked.open() };
            let done = cx.background_executor().spawn(done).await;
            this.update(cx, |this, cx| {
                this.busy = false;
                this.app.system_opened(&system, done);
                this.sync(cx);
            })
            .ok();
        })
        .detach();
        cx.notify();
    }
}
