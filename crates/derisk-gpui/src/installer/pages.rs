//! The installer's pages before the install: what it does, the disk, the
//! PIN and the last look.

use derisk_install::install::Request;
use gpui::{Context, Div, FontWeight, ParentElement, Styled, div, px};
use mcsapi_components_gpui::{Button, ButtonVariant, Checkbox, Tokens};

use super::InstallerView;
use crate::wizard::{Row, Rows, Stack, busy, notice, scrolling};

impl InstallerView {
    pub(super) fn welcome(&mut self, cx: &mut Context<Self>) -> Div {
        let t = Tokens::get(cx);
        let state = &self.state;
        let mut page = Stack::new()
            .item(format!(
                "This installs {} onto a disk of this computer, replacing everything on it.",
                state.name
            ))
            .space(8.0);
        if let Some(release) = &state.release {
            page = page.item(notice(
                &t,
                format!(
                    "The release in {release} is checked and installed from the medium, so no network is needed."
                ),
                false,
            ));
        } else if let Some(source) = &state.source {
            page = page.item(notice(
                &t,
                format!(
                    "The newest release is downloaded from {source} while it installs, so this needs a network."
                ),
                false,
            ));
        }
        if state.live {
            page = page
                .space(12.0)
                .item("You can try the desktop in an ephemeral session first. Nothing is written to any disk on this computer.")
                .space(8.0)
                .item(
                    div().flex().child(
                        Button::new("Try LosOS Desktop")
                            .id("try-live")
                            .variant(ButtonVariant::Secondary)
                            .on_click(cx.listener(|this, _, _, _| {
                                this.state.backend.send(&Request::TryLive);
                            })),
                    ),
                );
        }
        if state.backend_lost {
            page = page.space(8.0).item(notice(
                &t,
                "The installer's backend stopped. Restart the computer to try again.",
                true,
            ));
        }
        scrolling("welcome", page.into_div())
    }

    pub(super) fn disk_page(&mut self, cx: &mut Context<Self>) -> Div {
        let t = Tokens::get(cx);
        let mut page = div().size_full().flex().flex_col().gap(px(3.0));
        if let Some(message) = &self.state.error {
            page = page.child(notice(&t, message.clone(), true));
        }
        let Some(disks) = &self.state.disks else {
            return page.child(busy("Looking for disks…"));
        };
        if disks.is_empty() {
            return page.child(notice(
                &t,
                "No disk was found to install onto. The one this installer started from is not offered.",
                true,
            ));
        }
        let rows = disks
            .iter()
            .map(|d| {
                Row::new(
                    d.title(),
                    format!(
                        "{}{} · {}",
                        d.size_text(),
                        if d.removable { " · removable" } else { "" },
                        d.path
                    ),
                )
            })
            .collect();
        let this = cx.entity().downgrade();
        page.child(
            Rows::new("disks", rows, self.state.disk, &self.disks)
                .on_pick(move |index, _, cx| {
                    let _ = this.update(cx, |this, cx| {
                        this.state.disk = Some(index);
                        cx.notify();
                    });
                })
                .element(cx),
        )
    }

    pub(super) fn pin_page(&mut self, cx: &mut Context<Self>) -> Div {
        let t = Tokens::get(cx);
        let wanted = self.state.pin.wanted;
        let mut page = Stack::new()
            .item(
                div().flex().child(
                    Checkbox::new("pin-wanted", wanted)
                        .label("Ask for a PIN at startup")
                        .on_change(cx.listener(|this, on: &bool, _, cx| {
                            this.state.pin.wanted = *on;
                            cx.notify();
                        })),
                ),
            )
            .space(4.0)
            .item(
                div().text_color(t.muted_foreground).child(
                    "The system's data is encrypted, and this computer's security chip unlocks it only once the PIN is typed. Someone who takes the computer or its disk cannot read it without the PIN. Each person's own files are encrypted with their password either way.",
                ),
            )
            .space(12.0);
        if wanted {
            page = page
                .item(self.pin.element(&t))
                .item(self.pin_again.element(&t));
            if !self.state.pin.again.is_empty()
                && let Some(problem) = self.state.pin.problem()
            {
                page = page.item(notice(&t, problem, true));
            }
            page = page.item(notice(
                &t,
                "A recovery key is shown once the install is done. Keep it somewhere safe: it is the only way in if the PIN is forgotten.",
                false,
            ));
        }
        scrolling("pin", page.into_div())
    }

    pub(super) fn confirm_page(&mut self, cx: &mut Context<Self>) -> Div {
        let t = Tokens::get(cx);
        let Some(disk) = self.state.chosen() else {
            return div();
        };
        let mut page = Stack::new()
            .item(
                div()
                    .text_size(px(18.0))
                    .font_weight(FontWeight::MEDIUM)
                    .child(format!("{} ({})", disk.title(), disk.size_text())),
            )
            .item(div().text_color(t.muted_foreground).child(disk.path.clone()))
            .space(12.0)
            .item(notice(
                &t,
                "Everything on this disk will be erased: every partition, every file and any other system on it.",
                true,
            ));
        if self.state.pin.chosen().is_some() {
            page = page.space(8.0).item(notice(
                &t,
                "The system's data will be encrypted, and the computer will ask for the PIN at every start.",
                false,
            ));
        }
        page.into_div()
    }
}
