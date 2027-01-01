//! The map of the monitors, on which they are dragged to where they stand.

use derisk_settings::monitors::Monitor;
use derisk_words::t;
use gpui::{
    Context, Div, FontWeight, InteractiveElement as _, KeyDownEvent, MouseButton, MouseDownEvent,
    ParentElement as _, Role, SharedString, StatefulInteractiveElement as _, Styled as _, div,
    prelude::FluentBuilder as _, px,
};
use mcsapi_components_gpui::{Measure, Tokens};

use crate::SettingsWindow;

mod drag;
mod scale;

pub(crate) use drag::Drag;
use scale::Map;

impl SettingsWindow {
    /// The map. A press picks a monitor, a drag moves it beside the others,
    /// and so do the arrow keys.
    pub(super) fn map(&self, cx: &mut Context<Self>) -> Div {
        let tokens = Tokens::get(cx);
        let monitors = self.screens.ui().monitors();
        let mirrored = self.screens.ui().layout().mirrored();
        let spots = monitors.iter().map(|monitor| {
            let area = monitor.area().filter(|_| !mirrored);
            (monitor.mode().size(), area)
        });
        let map = Map::new(spots, self.room.page());
        let boxes = monitors.iter().zip(map.boxes()).enumerate();
        let boxes: Vec<_> = boxes
            .map(|(i, (monitor, at))| self.monitor_box(i, monitor, *at, cx))
            .collect();
        div()
            .relative()
            .w_full()
            .h(px(Map::height()))
            .overflow_hidden()
            .rounded(tokens.radius)
            .bg(tokens.muted)
            .child(Self::follow_drag(map.scale(), cx))
            .children(boxes)
    }

    /// A monitor on the map.
    fn monitor_box(
        &self,
        index: usize,
        monitor: &Monitor,
        [x, y, w, h]: [f32; 4],
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        let tokens = Tokens::get(cx);
        let drag = self.screens.drag();
        let by = drag.filter(|drag| drag.is_of(monitor));
        let by = by.and_then(Drag::by).unwrap_or_default();
        let chosen = self.screens.ui().chosen();
        let chosen = chosen.is_some_and(|chosen| chosen.name() == monitor.name());
        let (fill, text) = if chosen {
            (tokens.primary, tokens.primary_foreground)
        } else {
            (tokens.background, tokens.foreground)
        };
        let movable = self.movable(monitor);
        let (name, same) = (monitor.name().to_owned(), monitor.name().to_owned());
        let (across, down) = monitor.mode().size();
        let size = match monitor.area() {
            Some(_) => format!("{across} × {down}"),
            None => t!("Off").to_owned(),
        };
        div()
            .id(("monitor", index))
            .role(Role::Button)
            .aria_label(SharedString::from(format!("{}, {size}", monitor.label())))
            .absolute()
            .left(px(x + by.0 + 1.0))
            .top(px(y + by.1 + 1.0))
            .w(px(w - 2.0))
            .h(px(h - 2.0))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(Measure::space(2.0))
            .p(Measure::space(4.0))
            .overflow_hidden()
            .rounded(px(4.0))
            .bg(fill)
            .text_color(text)
            .text_size(Measure::text(12.0))
            .when(monitor.area().is_none(), |off| off.opacity(0.6))
            .cursor_pointer()
            .focusable()
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .max_w_full()
                    .truncate()
                    .child(monitor.label().to_owned()),
            )
            .child(div().max_w_full().truncate().child(size))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    this.screens.choose(&name);
                    *this.screens.drag_mut() = movable.then(|| Drag::new(&name, event.position));
                    cx.notify();
                }),
            )
            .on_key_down(cx.listener(move |this, event: &KeyDownEvent, _, cx| {
                this.monitor_key(&same, &event.keystroke.key, cx);
            }))
    }
}
