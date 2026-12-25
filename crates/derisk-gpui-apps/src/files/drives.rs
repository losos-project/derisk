//! The drives under the places, each with a button that ejects it.

use std::time::Duration;

use derisk_files::Drive;
use gpui::{
    AnyElement, Context, IntoElement, ParentElement, StatefulInteractiveElement as _, Styled, div,
};
use mcsapi_components_gpui::{Button, ButtonSize, ButtonVariant};

use super::Files;
use derisk_gpui_kit::frame::Frame;

impl Files {
    /// Looks for drives plugged in or pulled out for as long as the window
    /// is open.
    pub(super) fn watch_drives(cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(2)).await;
                let live = this.update(cx, |this, cx| {
                    if this.app.look_for_drives() {
                        cx.notify();
                    }
                });
                if live.is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    /// One entry of the sidebar for each drive. On a phone the entries are
    /// tabs, as wide as their names.
    pub(super) fn drives(&self, phone: bool, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let cwd = self.app.browser.as_ref().map(|b| b.cwd().to_owned());
        let mut entries = Vec::new();
        for (index, drive) in self.app.drives.iter().enumerate() {
            let open = cwd.as_ref() == Some(&drive.path);
            let target = drive.path.clone();
            let mut name = div().whitespace_nowrap().child(drive.name.clone());
            if !phone {
                name = name.flex_1().min_w_0().overflow_hidden().text_ellipsis();
            }
            let mut entry = Frame::nav_item(cx, ("drive", index), open)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.app.open_place(&target);
                    this.sync(cx);
                }))
                .child(name);
            if drive.eject_argv().is_some() {
                entry = entry.child(self.eject_button(drive.clone(), cx));
            }
            entries.push(entry.into_any_element());
        }
        entries
    }

    fn eject_button(&self, drive: Drive, cx: &mut Context<Self>) -> Button {
        Button::new("Eject")
            .id(format!("eject-{}", drive.path.display()))
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Sm)
            .enabled(!self.ejecting)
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
        self.ejecting = true;
        cx.spawn(async move |this, cx| {
            let ejected = drive.clone();
            let done = cx
                .background_executor()
                .spawn(async move { ejected.eject() })
                .await;
            this.update(cx, |this, cx| {
                this.ejecting = false;
                this.app.ejected(&drive, done);
                this.sync(cx);
            })
            .ok();
        })
        .detach();
        cx.notify();
    }
}
