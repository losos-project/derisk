//! The Privacy page's Flatpak apps: the list and the filter, and why there
//! is none yet.

use gpui::{
    AnyElement, Context, IntoElement, ParentElement, StatefulInteractiveElement, Styled, div, px,
};
use mcsapi_components_gpui::{Button, ButtonSize, ButtonVariant, Input, ScrollArea};

use crate::{
    frame::Frame,
    settings::{SettingsWindow, field::Field},
};

impl SettingsWindow {
    /// A card with room for the list of apps, 220 wide, beside what one may
    /// reach: the gap, the three answers and the card's own edges.
    const BESIDE_APPS: f32 = 220.0 + 16.0 + 172.0 + 34.0;

    /// The apps heading, filter and list, with the selected app beside it.
    pub(super) fn flatpak_apps(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let ui = self.app.privacy_ui();
        if ui.apps().is_none() {
            ui.scan(false);
        }
        ui.poll_status();
        let machine = ui.machine();
        let notice = ui.notice().cloned();
        let status = ui.status().map(str::to_owned);
        let apps: Vec<(String, String, bool)> = ui
            .apps()
            .unwrap_or_default()
            .iter()
            .map(|a| (a.id.clone(), a.name.clone(), !a.overrides.is_empty()))
            .collect();
        let selected = ui.selected().map(str::to_owned);
        let intro = match &machine {
            Some(machine) => format!(
                "Flatpak apps run in the {machine} machine. What each may reach there; \
                 changes apply right away and take effect when the app next starts."
            ),
            None => "What each app may reach. Changes apply right away and take effect when \
                     the app next starts."
                .to_owned(),
        };
        let filter = self.field(Field::Filter, cx);
        let mut top = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.0))
            .child(Input::new(&filter).width(200.0))
            .child(
                Button::new("Rescan")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .on_click(cx.listener(|this, _, _, cx| {
                        let ui = this.app.privacy_ui();
                        ui.scan(true);
                        ui.forget_portals();
                        cx.notify();
                    })),
            );
        if let Some(status) = status {
            top = top.child(Frame::subheading(cx, status));
        }
        let mut parts = vec![
            Self::heading("Flatpak apps").into_any_element(),
            Frame::note(cx, intro).w_full().into_any_element(),
            top.into_any_element(),
        ];
        if let Some((notice, startable)) = notice {
            parts.push(Frame::note(cx, notice).into_any_element());
            if startable && let Some(machine) = machine {
                parts.push(
                    Button::new(format!("Start {machine}"))
                        .id("start-machine")
                        .size(ButtonSize::Sm)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.app.privacy_ui().start();
                            cx.notify();
                        }))
                        .into_any_element(),
                );
            }
        } else if apps.is_empty() {
            parts.push(Frame::note(cx, "No Flatpak apps are installed.").into_any_element());
        } else {
            let needle = self.typed(Field::Filter, cx).to_lowercase();
            let list = Self::app_list(cx, &apps, &needle, selected.as_deref());
            let index = selected
                .as_ref()
                .and_then(|id| apps.iter().position(|a| &a.0 == id));
            let detail = match index {
                Some(index) => self.app_permissions(index, cx),
                None => Frame::note(cx, "Pick an app to see what it may reach.").into_any_element(),
            };
            let both = div().flex().gap(px(16.0));
            let narrow = self.phone || self.room.card() < Self::BESIDE_APPS;
            let both = if narrow { both.flex_col() } else { both };
            parts.push(
                both.child(list)
                    .child(div().flex_1().min_w_0().child(detail))
                    .into_any_element(),
            );
        }
        Self::section(parts).gap(px(10.0)).into_any_element()
    }

    /// The scrolling list of apps matching `needle`.
    fn app_list(
        cx: &mut Context<Self>,
        apps: &[(String, String, bool)],
        needle: &str,
        selected: Option<&str>,
    ) -> AnyElement {
        let rows = apps
            .iter()
            .filter(|(id, name, _)| {
                needle.is_empty()
                    || name.to_lowercase().contains(needle)
                    || id.to_lowercase().contains(needle)
            })
            .map(|(id, name, changed)| {
                let pick = id.clone();
                Frame::list_row(cx, format!("app-{id}"), selected == Some(id.as_str()))
                    .px(px(10.0))
                    .py(px(6.0))
                    .child(div().min_w_0().truncate().child(name.clone()))
                    .children(changed.then_some("\u{a0}•"))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.app.privacy_ui().select(&pick);
                        cx.notify();
                    }))
            });
        let list = ScrollArea::down("flatpak-apps").up_to(420.0);
        div()
            .w(px(220.0))
            .flex_none()
            .child(list.gap(px(2.0)).children(rows))
            .into_any_element()
    }
}
