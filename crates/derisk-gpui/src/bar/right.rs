//! The bar's right side: what wants a look, the tray, the battery and the
//! clock.

use derisk_bar::{Chip, Press};
use gpui::{
    AnyElement, Context, InteractiveElement as _, IntoElement, MouseButton, MouseDownEvent,
    ParentElement, SharedString, StatefulInteractiveElement as _, Styled, div, img, px,
};
use mcsapi_components_gpui::ui::{Icon, IconName, IconSize};

use super::{Bar, menu::Owner, parts::Parts};

impl Bar {
    pub(super) fn right(&self, parts: &Parts, cx: &mut Context<Self>) -> AnyElement {
        let chips = self
            .bar
            .chips
            .iter()
            .enumerate()
            .map(|(index, chip)| Self::chip(parts, index, chip, cx))
            .collect::<Vec<_>>();
        let tray = self.icons.items().iter().map(|item| {
            let id = item.id.clone();
            let slot = parts.slot(SharedString::from(format!("tray-{}", item.id)));
            let slot = match self.icons.get(&item.id) {
                Some(picture) => slot.child(img(picture).size(px(18.0))),
                None => slot.child(Icon::new(IconName::Circle).size(IconSize::Small)),
            };
            let menu = item.menu.clone();
            let owner = id.clone();
            slot.on_click(cx.listener(move |this, _, _, cx| {
                this.press(
                    Press::Tray {
                        id: id.clone(),
                        item: None,
                    },
                    cx,
                );
            }))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                    this.open_menu(
                        Owner::Tray(owner.clone()),
                        menu.clone(),
                        event.position,
                        window,
                        cx,
                    );
                }),
            )
        });
        let tray = tray.collect::<Vec<_>>();
        let keyboard = self.bar.keyboard_button.then(|| {
            parts
                .tool("keyboard", IconName::Keyboard)
                .on_click(cx.listener(|this, _, _, cx| this.press(Press::Keyboard, cx)))
        });
        let battery = self.bar.battery.map(|charge| {
            let suffix = if charge.charging { " ⚡" } else { "" };
            div().child(format!("{}%{suffix}", charge.percent))
        });
        let clock = match &self.bar.date {
            Some(date) => format!("{date}  {}", self.bar.time),
            None => self.bar.time.clone(),
        };
        div()
            .flex_none()
            .flex()
            .items_center()
            .gap(px(8.0))
            .children(chips)
            .children(keyboard)
            .children(tray)
            .children(battery)
            .child(div().child(clock))
            .into_any_element()
    }

    fn chip(parts: &Parts, index: usize, chip: &Chip, cx: &mut Context<Self>) -> AnyElement {
        let id = SharedString::from(format!("chip-{index}"));
        match chip {
            Chip::Attention { window, icon, .. } => {
                let window = *window;
                let icon = match icon {
                    Some(path) => Icon::from_path(SharedString::from(path.clone())),
                    None => Icon::new(IconName::Bell),
                };
                parts
                    .slot(id)
                    .child(icon.size(IconSize::Small))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.press(Press::Focus { window }, cx);
                    }))
                    .into_any_element()
            }
            Chip::Machine { machine } => parts
                .dot(id, machine.rgb)
                .on_click(cx.listener(|this, _, _, cx| this.press(Press::Machines, cx)))
                .into_any_element(),
            Chip::KeptAwake => parts
                .slot(id)
                .child(Icon::new(IconName::Screen).size(IconSize::Small))
                .into_any_element(),
            Chip::Failed { count } => parts
                .slot(id)
                .w_auto()
                .px(px(6.0))
                .gap(px(4.0))
                .child(Icon::new(IconName::Warning).size(IconSize::Small))
                .child(count.to_string())
                .on_click(cx.listener(|this, _, _, cx| this.press(Press::Palette, cx)))
                .into_any_element(),
            Chip::Agent { .. } => parts
                .slot(id)
                .child(Icon::new(IconName::Sparkle).size(IconSize::Small))
                .on_click(cx.listener(|this, _, _, cx| this.press(Press::Palette, cx)))
                .into_any_element(),
        }
    }
}
