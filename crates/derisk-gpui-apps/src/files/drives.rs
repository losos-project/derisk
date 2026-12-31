//! The drives under the places: the open ones, each with a button that
//! ejects it, and the computer's own that a click opens.

use std::time::Duration;

use derisk_files::{ClosedDrive, Devices, Drive};
use gpui::{
    AnyElement, Context, Div, IntoElement, ParentElement, StatefulInteractiveElement as _, Styled,
    div,
};
use mcsapi_components_gpui::{Button, ButtonSize, ButtonVariant};

use super::Files;
use derisk_gpui_kit::frame::Frame;

impl Files {
    /// Looks for drives plugged in or pulled out for as long as the window
    /// is open.
    pub(super) fn watch_drives(cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let mut seen = Devices::default();
            loop {
                let now = Devices::now();
                let mut closed = None;
                if now != seen {
                    seen = now;
                    let found = async { ClosedDrive::found() };
                    closed = Some(cx.background_executor().spawn(found).await);
                }
                let live = this.update(cx, |this, cx| {
                    let changed = this.app.look_for_drives();
                    let closed = closed.filter(|closed| *closed != this.app.closed);
                    if changed || closed.is_some() {
                        cx.notify();
                    }
                    if let Some(closed) = closed {
                        this.app.closed = closed;
                    }
                });
                if live.is_err() {
                    break;
                }
                cx.background_executor().timer(Duration::from_secs(2)).await;
            }
        })
        .detach();
    }

    /// The name in an entry, cut off where the sidebar ends.
    pub(super) fn named(name: &str, phone: bool) -> Div {
        let name = div().whitespace_nowrap().child(name.to_owned());
        if phone {
            return name;
        }
        name.flex_1().min_w_0().overflow_hidden().text_ellipsis()
    }

    /// One entry of the sidebar for each drive. On a phone the entries are
    /// tabs, as wide as their names.
    pub(super) fn drives(&self, phone: bool, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let cwd = self.app.browser.as_ref().map(|b| b.cwd().to_owned());
        let mut entries = Vec::new();
        for (index, drive) in self.app.drives.iter().enumerate() {
            let open = cwd.as_ref() == Some(&drive.path);
            let target = drive.path.clone();
            let mut entry = Frame::nav_item(cx, ("drive", index), open)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.app.open_place(&target);
                    this.sync(cx);
                }))
                .child(Self::named(&drive.name, phone));
            if drive.eject_argv().is_some() {
                entry = entry.child(self.eject_button(drive.clone(), cx));
            }
            entries.push(entry.into_any_element());
        }
        for (index, drive) in self.app.closed.iter().enumerate() {
            let target = drive.clone();
            let entry = Frame::nav_item(cx, ("closed-drive", index), false)
                .on_click(cx.listener(move |this, _, _, cx| this.open_drive(target.clone(), cx)))
                .child(Self::named(drive.name(), phone));
            entries.push(entry.into_any_element());
        }
        entries
    }

    /// Opens `drive` off the window's thread, which the password dialog and
    /// the drive's machine take a while for, and then goes to it.
    fn open_drive(&mut self, drive: ClosedDrive, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.app.error = None;
        self.app.status = Some(format!("Opening {}…", drive.name()));
        self.busy = true;
        cx.spawn(async move |this, cx| {
            let asked = drive.clone();
            let done = cx
                .background_executor()
                .spawn(async move { asked.open() })
                .await;
            this.update(cx, |this, cx| {
                this.busy = false;
                this.app.opened(&drive, done);
                this.sync(cx);
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    fn eject_button(&self, drive: Drive, cx: &mut Context<Self>) -> Button {
        Button::new("Eject")
            .id(format!("eject-{}", drive.path.display()))
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Sm)
            .enabled(!self.busy)
            .on_click(cx.listener(move |this, _, _, cx| {
                // The entry under it opens the drive.
                cx.stop_propagation();
                this.eject(drive.clone(), cx);
            }))
    }

    /// Ejects `drive` off the window's thread, since what was copied to it
    /// is written out first.
    fn eject(&mut self, drive: Drive, cx: &mut Context<Self>) {
        self.app.error = None;
        self.app.status = Some(format!("Ejecting {}…", drive.name));
        self.busy = true;
        cx.spawn(async move |this, cx| {
            let ejected = drive.clone();
            let done = cx
                .background_executor()
                .spawn(async move { ejected.eject() })
                .await;
            this.update(cx, |this, cx| {
                this.busy = false;
                this.app.ejected(&drive, done);
                this.sync(cx);
            })
            .ok();
        })
        .detach();
        cx.notify();
    }
}
