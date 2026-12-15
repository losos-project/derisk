//! The Backups page's box, and signing in to what it offers.

use derisk_settings::backup::Status;
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div, px};
use mcsapi_components_gpui::{Button, ButtonSize, ButtonVariant, Input};

use crate::{
    frame::Frame,
    settings::{SettingsWindow, field::Field},
};

impl SettingsWindow {
    pub(super) fn the_box(
        &mut self,
        status: &Status,
        free: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mut parts = vec![Self::heading("Box").into_any_element()];
        if status.routed && status.machines.is_empty() {
            parts.push(
                Frame::note(
                    cx,
                    "This computer reaches LosOS boxes through the LosOS boxes machine. Make \
                     one in Machines from the losos-boxes template.",
                )
                .w_full()
                .into_any_element(),
            );
        } else if status.routed {
            parts.push(
                Frame::note(
                    cx,
                    "Backups go through the LosOS boxes machine, which starts for a backup when \
                     it is not running.",
                )
                .w_full()
                .into_any_element(),
            );
        }
        if !status.box_name.is_empty() {
            parts.push(
                div()
                    .child(format!("Backing up to {}", status.box_name))
                    .into_any_element(),
            );
            parts.push(
                Frame::note(
                    cx,
                    format!("Certificate fingerprint {}", status.fingerprint),
                )
                .into_any_element(),
            );
        }
        let start = self.app.backup_ui().box_typed().to_owned();
        let input = self.field_from(Field::BoxName, start, cx);
        let typed = self.typed(Field::BoxName, cx);
        self.app.backup_ui().type_box(&typed);
        if !status.boxes.is_empty() {
            let mut row = div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(8.0))
                .child("Found");
            for name in &status.boxes {
                let pick = name.clone();
                row = row.child(
                    Button::new(name.clone())
                        .id(format!("box-{name}"))
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.type_into(Field::BoxName, pick.clone(), cx);
                        })),
                );
            }
            parts.push(row.into_any_element());
        }
        let name = typed.trim();
        let change = !name.is_empty() && name != status.box_name;
        let label = if status.box_name.is_empty() {
            "Use this box"
        } else {
            "Change box"
        };
        parts.push(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(8.0))
                .child(Input::new(&input).width(240.0))
                .child(
                    Button::new(label)
                        .enabled(change && free)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.app.backup_ui().choose_box();
                            cx.notify();
                        })),
                )
                .into_any_element(),
        );
        if !status.box_name.is_empty() {
            parts.push(
                Frame::note(cx, "Changing the box signs you out of both apps.").into_any_element(),
            );
        }
        Self::section(parts).into_any_element()
    }
}
