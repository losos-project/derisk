//! The disks to install onto, and the last look before they are erased.

use derisk_words::t;
use gpui::{Context, Div, FontWeight, ParentElement, Styled, div, px};
use mcsapi_components_gpui::{ScrollArea, Tokens};

use super::InstallerView;
use derisk_gpui_wizard::{Row, Rows, Stack, alarm, busy, filled, notice, scrolling};

impl InstallerView {
    pub(super) fn disk_page(&mut self, cx: &mut Context<Self>) -> Div {
        let t = Tokens::get(cx);
        let mut page = ScrollArea::down("disk-page").gap(px(8.0));
        if let Some(message) = &self.state.error {
            page = page.child(alarm(&t, message.clone()));
        }
        let choice = &self.state.disks;
        let Some(disks) = &choice.listed else {
            return filled(page.child(busy(t!("Looking for disks…"))));
        };
        if disks.is_empty() {
            return filled(page.child(alarm(
                &t,
                t!("No disk was found to install onto. The one this installer started from is not offered."))));
        }
        let several = choice.can_join();
        let rows = disks
            .iter()
            .map(|d| {
                Row::new(
                    d.title(),
                    format!(
                        "{}{}{} · {}",
                        d.size_text(),
                        if d.removable { " · " } else { "" },
                        if d.removable { t!("removable") } else { "" },
                        d.path
                    ),
                )
            })
            .collect();
        let this = cx.entity().downgrade();
        page = page.child(
            Rows::new("disks", rows, choice.rows(), &self.disks)
                .several(several)
                .on_pick(move |index, _, cx| {
                    let _ = this.update(cx, |this, cx| {
                        this.state.disks.click(index);
                        cx.notify();
                    });
                })
                .element(cx),
        );
        // Here before any is switched on: put in later, it would move the rows
        // from under the pointer.
        if several {
            page = page.child(notice(
                &t,
                t!("Turn on several to use them as one system. It needs all of them to start, and if one fails, everyone's files are lost.")));
        }
        filled(page)
    }

    pub(super) fn confirm_page(&mut self, cx: &mut Context<Self>) -> Div {
        let t = Tokens::get(cx);
        let mut page = Stack::new();
        for disk in self.state.disks.chosen() {
            page = page
                .item(
                    div()
                        .text_size(px(18.0))
                        .font_weight(FontWeight::MEDIUM)
                        .child(format!("{} ({})", disk.title(), disk.size_text())),
                )
                .item(
                    div()
                        .text_color(t.muted_foreground)
                        .child(disk.path.clone()),
                )
                .space(4.0);
        }
        let everything = if self.state.disks.chosen().count() > 1 {
            t!(
                "Everything on these disks will be erased: every partition, every file and any other system on them."
            )
        } else {
            t!(
                "Everything on this disk will be erased: every partition, every file and any other system on it."
            )
        };
        page = page.space(8.0).item(alarm(&t, everything));
        if self.state.pin.chosen().is_some() {
            page = page.space(8.0).item(notice(
                &t,
                t!("The system's data will be encrypted, and the computer will ask for the PIN at every start.")));
        }
        scrolling("confirm", page.into_div())
    }
}
