//! The bar's right side, laid out from the right edge: the clock,
//! the battery, what wants a look, the keyboard button and the tray.

use derisk_bar::{Chip, Press};
use gpui::{
    AnyElement, Context, InteractiveElement as _, IntoElement, MouseButton, MouseDownEvent,
    ParentElement, SharedString, StatefulInteractiveElement as _, Styled, div, img, px,
};
use mcsapi_components_gpui::ScrollArea;

use super::{
    Bar,
    look::Look,
    menu::Owner,
    parts::{dot, flat},
};
use derisk_gpui_kit::say::Reads;

impl Bar {
    /// How far the ring around a window that wants a look reaches out.
    const RING: f32 = 3.0;

    pub(super) fn right(&self, look: &Look, cx: &mut Context<Self>) -> AnyElement {
        let keyboard = self.content.keyboard.button.then(|| {
            let color = if self.content.keyboard.showing {
                look.accent
            } else {
                look.ink
            };
            flat("keyboard", "On-screen keyboard", look)
                .child(self.glyphs.show("input-keyboard", 16.0, color))
                .on_click(cx.listener(|this, _, _, cx| this.press(Press::Keyboard, cx)))
                .into_any_element()
        });
        // The chips are in order from the right edge.
        let chips = self
            .content
            .chips
            .iter()
            .enumerate()
            .rev()
            .map(|(index, chip)| self.chip(look, index, chip, cx))
            .collect::<Vec<_>>();
        let battery = self.content.battery.map(|charge| {
            let name = derisk_icons::battery(charge.percent, charge.charging);
            div()
                .flex_none()
                .flex()
                .items_center()
                .gap(px(3.0))
                .child(self.glyphs.show(&name, 16.0, look.ink))
                .child(div().reads("battery", format!("{}%", charge.percent)))
        });
        let clock = match &self.content.date {
            Some(date) => format!("{date}  {}", self.content.time),
            None => self.content.time.clone(),
        };
        let status = self.tray(look, cx).into_iter();
        let status = status.chain(keyboard).chain(chips).enumerate();
        let status = status.map(|(index, item)| self.status.hold(index, item));
        // The battery and the clock are not in it: they always show.
        let status = ScrollArea::across("status")
            .track(&self.status.list)
            .bar_outside(Look::BAR)
            .h(px(look.height))
            .items_center()
            .gap(px(12.0))
            .px(px(Self::RING))
            .children(status.collect::<Vec<_>>());
        div()
            .min_w_0()
            .pl(px(12.0 - Self::RING))
            .h_full()
            .flex()
            .items_center()
            .child(status)
            .child(
                div()
                    .flex_none()
                    .ml(px(12.0 - Self::RING))
                    .flex()
                    .items_center()
                    .gap(px(12.0))
                    .children(battery)
                    .child(div().flex_none().reads("clock", clock)),
            )
            .into_any_element()
    }

    /// The tray's icons, in order, each as wide as the bar's icons.
    fn tray(&self, look: &Look, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let side = look.tray();
        self.icons
            .items()
            .iter()
            .map(|item| {
                let id = item.id.clone();
                let owner = item.id.clone();
                let menu = item.menu.clone();
                let slot = flat(
                    SharedString::from(format!("tray-{}", item.id)),
                    item.title.clone(),
                    look,
                );
                let slot = match self.icons.get(&item.id) {
                    Some(picture) => slot.child(img(picture).size(px(side))),
                    None => slot.child(self.glyphs.show("dialog-information", side, look.ink)),
                };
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
                        let owner = Owner::Tray(owner.clone());
                        let at = gpui::Bounds::new(event.position, gpui::size(px(0.0), px(0.0)));
                        this.open_menu(owner, menu.clone(), at, window, cx);
                    }),
                )
                .into_any_element()
            })
            .collect()
    }

    /// One indicator: a 14 pixel icon, the count
    /// after it, and nothing around them.
    fn chip(&self, look: &Look, index: usize, chip: &Chip, cx: &mut Context<Self>) -> AnyElement {
        let id = SharedString::from(format!("chip-{index}"));
        let name = chip.label();
        let counted = |icon: &str, color, count: Option<usize>| {
            flat(id.clone(), name.clone(), look)
                .gap(px(4.0))
                .text_color(color)
                .child(self.glyphs.show(icon, 14.0, color))
                .children(count.map(|count| count.to_string()))
        };
        match chip {
            Chip::Attention { window, icon, .. } => {
                let window = *window;
                let side = 18.0;
                let picture = icon.as_ref().map_or_else(
                    || self.glyphs.show("dialog-information", 16.0, look.ink),
                    |path| {
                        img(std::path::PathBuf::from(path))
                            .flex_none()
                            .size(px(16.0))
                            .into_any_element()
                    },
                );
                flat(id, name, look)
                    .relative()
                    .size(px(side))
                    .justify_center()
                    .child(
                        div()
                            .absolute()
                            .top(px(side / 2.0 - side * 0.65))
                            .left(px(side / 2.0 - side * 0.65))
                            .size(px(side * 1.3))
                            .rounded_full()
                            .border_2()
                            .border_color(look.accent),
                    )
                    .child(picture)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.press(Press::Focus { window }, cx);
                    }))
                    .into_any_element()
            }
            Chip::Machine { machine, starting } => dot(id, name, machine.rgb, !starting, look)
                .on_click(cx.listener(|this, _, _, cx| this.press(Press::Machines, cx)))
                .into_any_element(),
            // In words: it is what the person waits for, and there is no
            // window yet to say so.
            Chip::Opening { .. } => div()
                .id(id)
                .flex_none()
                .text_color(look.ink)
                .reads("opening", name)
                .into_any_element(),
            Chip::KeptAwake => counted("video-display", look.ink, None).into_any_element(),
            Chip::Failed { count } => counted("dialog-warning", look.ink, Some(*count))
                .on_click(cx.listener(|this, _, _, cx| this.press(Press::Failed, cx)))
                .into_any_element(),
            Chip::Agent { unseen, .. } => {
                counted("tool-magic", look.accent, Some(*unseen).filter(|n| *n > 0))
                    .on_click(cx.listener(|this, _, _, cx| this.press(Press::Agent, cx)))
                    .into_any_element()
            }
        }
    }
}
