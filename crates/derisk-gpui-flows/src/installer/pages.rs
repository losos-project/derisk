//! The installer's pages before the install, besides the disk's: what it
//! does and the PIN.

use derisk_install::install::Request;
use gpui::{Context, Div, ParentElement, Styled, div};
use mcsapi_components_gpui::{Button, ButtonVariant, Checkbox, Tokens};

use super::InstallerView;
use derisk_gpui_wizard::{Stack, alarm, notice, scrolling};

impl InstallerView {
    pub(super) fn welcome(&mut self, cx: &mut Context<Self>) -> Div {
        let t = Tokens::get(cx);
        let state = &self.state;
        let mut page = Stack::new();
        if let Some(release) = &state.release {
            page = page.item(notice(
                &t,
                format!(
                    "The release in {release} is checked and installed from the medium, so no network is needed."
                )));
        } else if let Some(source) = &state.source {
            page = page.item(notice(
                &t,
                format!(
                    "The newest release is downloaded from {source} while it installs, so this needs a network."
                )));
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
            page = page.space(8.0).item(alarm(
                &t,
                "The installer's backend stopped. Restart the computer to try again.",
            ));
        }
        scrolling("welcome", page.into_div())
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
                page = page.item(alarm(&t, problem));
            }
            page = page.item(notice(
                &t,
                "A recovery key is shown once the install is done. Keep it somewhere safe: it is the only way in if the PIN is forgotten."));
        }
        scrolling("pin", page.into_div())
    }
}
