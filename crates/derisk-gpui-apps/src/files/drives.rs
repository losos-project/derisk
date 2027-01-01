//! The drives and the network shares under the places: the mounted ones, each
//! with Eject under it while its files are shown, and the computer's own that
//! a click opens.

use derisk_words::t;
use std::time::Duration;

use derisk_files::{Browser, ClosedDrive, Devices, Drive};
use gpui::{
    AnyElement, Context, IntoElement, ParentElement, StatefulInteractiveElement as _, Styled,
    Window, div, prelude::FluentBuilder as _,
};
use mcsapi_components_gpui::{Button, ButtonSize, ButtonVariant};

use super::{Files, sidebar::Folder};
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
                    let changed = this.app.look_for_drives() | this.app.look_for_pins();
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

    /// One entry of the sidebar for each drive, the open ones first. On a
    /// phone the entries are tabs, as wide as their names.
    pub(super) fn drives(&self, phone: bool, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut entries = self.mounted(false, phone, cx);
        for (index, drive) in self.app.closed.iter().enumerate() {
            let target = drive.clone();
            let entry = Frame::nav_item(cx, ("closed-drive", index), false)
                .on_click(cx.listener(move |this, _, window, cx| {
                    if target.is_encrypted() {
                        this.app.error = None;
                        this.app.ask_password(&target);
                        this.show_prompt(window, cx);
                    } else {
                        this.open_drive(target.clone(), None, window, cx);
                    }
                }))
                .child(self.glyphs.entry(drive.icon(), cx))
                .child(Self::named(drive.name(), phone));
            entries.push(entry.into_any_element());
        }
        entries
    }

    /// One entry for each folder that another computer shares.
    pub(super) fn shares(&self, phone: bool, cx: &mut Context<Self>) -> Vec<AnyElement> {
        self.mounted(true, phone, cx)
    }

    /// The network shares that are mounted, or the drives.
    fn mounted(&self, shares: bool, phone: bool, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut entries = Vec::new();
        for (index, drive) in self.app.drives.iter().enumerate() {
            if drive.is_share() != shares {
                continue;
            }
            let folder = Folder {
                id: ("drive", index),
                icon: drive.icon(),
                name: &drive.name,
                path: &drive.path,
            };
            let entry = self.folder(folder, phone, cx).into_any_element();
            let cwd = self.app.browser.as_ref().map(Browser::cwd);
            let open = cwd.is_some_and(|cwd| cwd.starts_with(&drive.path));
            let eject = (open && drive.eject_argv().is_some())
                .then(|| div().flex().child(self.eject_button(drive.clone(), cx)));
            let unfolded = div().flex_none().flex().when(!phone, Styled::flex_col);
            entries.push(unfolded.child(entry).children(eject).into_any_element());
        }
        entries
    }

    /// Opens `drive` off the window's thread, which the password dialog and
    /// the drive's machine take a while for, and then goes to it.
    pub(super) fn open_drive(
        &mut self,
        drive: ClosedDrive,
        password: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.busy {
            return;
        }
        self.app.error = None;
        self.app.status = Some(t!("Opening %{name}…", name = drive.name()));
        self.busy = true;
        cx.spawn_in(window, async move |this, cx| {
            let asked = drive.clone();
            let done = cx
                .background_executor()
                .spawn(async move { asked.open(password.as_deref()) })
                .await;
            this.update_in(cx, |this, window, cx| {
                this.busy = false;
                this.app.opened(&drive, done);
                this.show_prompt(window, cx);
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    fn eject_button(&self, drive: Drive, cx: &mut Context<Self>) -> Button {
        Button::new(t!("Eject"))
            .id(format!("eject-{}", drive.path.display()))
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Sm)
            .enabled(!self.busy)
            .on_click(cx.listener(move |this, _, _, cx| this.eject(drive.clone(), cx)))
    }

    /// Ejects `drive` off the window's thread, since what was copied to it
    /// is written out first.
    fn eject(&mut self, drive: Drive, cx: &mut Context<Self>) {
        self.app.error = None;
        self.app.status = Some(t!("Ejecting %{name}…", name = drive.name));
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
