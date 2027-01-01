//! Moving a monitor on the map, with the pointer or the arrow keys.

use derisk_nearest::Nearest;
use derisk_settings::monitors::Monitor;
use gpui::{
    Context, IntoElement, MouseMoveEvent, MouseUpEvent, Pixels, Point, Styled as _, canvas,
};

use crate::SettingsWindow;

/// A monitor being dragged.
pub(crate) struct Drag {
    name: String,
    /// Where it was taken, and the pointer since.
    from: Point<Pixels>,
    to: Point<Pixels>,
    /// Dropped, and shown there until the session says where it goes.
    dropped: bool,
}

impl Drag {
    pub(super) fn new(name: &str, at: Point<Pixels>) -> Self {
        Self {
            name: name.to_owned(),
            from: at,
            to: at,
            dropped: false,
        }
    }

    /// Whether it is `monitor` that is dragged.
    pub(super) fn is_of(&self, monitor: &Monitor) -> bool {
        self.name == monitor.name()
    }

    /// How far the pointer went, once that is more than a click's.
    pub(super) fn by(&self) -> Option<(f32, f32)> {
        let by = self.to - self.from;
        let (x, y) = (f32::from(by.x), f32::from(by.y));
        (x.hypot(y) > 4.0).then_some((x, y))
    }
}

impl SettingsWindow {
    /// Whether a monitor has a place among others.
    pub(super) fn movable(&self, monitor: &Monitor) -> bool {
        let on = self
            .screens
            .ui()
            .monitors()
            .iter()
            .filter(|m| m.area().is_some());
        monitor.area().is_some() && on.count() > 1 && !self.screens.ui().layout().mirrored()
    }

    /// Follows the pointer over the whole window while it has a monitor.
    pub(super) fn follow_drag(scale: f32, cx: &Context<Self>) -> impl IntoElement + use<> {
        let view = cx.entity();
        canvas(
            |_, _, _| (),
            move |_, (), window, _| {
                // Also without a drag: a press and its release can both come
                // before the next frame.
                let moved = view.clone();
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                    if phase.bubble() {
                        moved.update(cx, |this, cx| {
                            let drag = this.screens.drag_mut().as_mut();
                            if let Some(drag) = drag.filter(|drag| !drag.dropped) {
                                drag.to = event.position;
                                cx.notify();
                            }
                        });
                    }
                });
                window.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| {
                    if phase.bubble() {
                        view.update(cx, |this, cx| this.drop_monitor(scale, cx));
                    }
                });
            },
        )
        .absolute()
        .size_full()
    }

    /// Lets the dragged monitor go where it is.
    fn drop_monitor(&mut self, scale: f32, cx: &mut Context<Self>) {
        let Some(drag) = self
            .screens
            .drag_mut()
            .as_mut()
            .filter(|drag| !drag.dropped)
        else {
            return;
        };
        drag.dropped = true;
        let name = drag.name.clone();
        let Some((x, y)) = drag.by() else {
            *self.screens.drag_mut() = None;
            return cx.notify();
        };
        let (x, y): (i32, i32) = ((x * scale).round().nearest(), (y * scale).round().nearest());
        self.move_monitor(&name, |[left, top, ..], _| (left + x, top + y), cx);
    }

    /// Puts the monitor on the side of the others an arrow key points to.
    pub(super) fn monitor_key(&mut self, name: &str, key: &str, cx: &mut Context<Self>) {
        let edge = match key {
            "enter" | "space" => {
                self.screens.choose(name);
                return cx.notify();
            }
            "left" => |[_, y, w, _]: [i32; 4], all: [i32; 4]| (all[0] - w, y),
            "right" => |[_, y, ..]: [i32; 4], all: [i32; 4]| (all[2], y),
            "up" => |[x, _, _, h]: [i32; 4], all: [i32; 4]| (x, all[1] - h),
            "down" => |[x, ..]: [i32; 4], all: [i32; 4]| (x, all[3]),
            _ => return,
        };
        cx.stop_propagation();
        self.move_monitor(name, edge, cx);
    }

    /// Moves a monitor to where `to` says, from its area and the edges of
    /// all the others together.
    fn move_monitor(
        &mut self,
        name: &str,
        to: impl Fn([i32; 4], [i32; 4]) -> (i32, i32),
        cx: &mut Context<Self>,
    ) {
        let monitors = self.screens.ui().monitors();
        let (own, others): (Vec<_>, Vec<_>) = monitors.iter().partition(|m| m.name() == name);
        let own = own
            .first()
            .filter(|m| self.movable(m))
            .and_then(|m| m.area());
        let areas = others.iter().filter_map(|m| m.area());
        let edges = areas
            .map(|[x, y, w, h]| [x, y, x + w, y + h])
            .reduce(|a, b| {
                [
                    a[0].min(b[0]),
                    a[1].min(b[1]),
                    a[2].max(b[2]),
                    a[3].max(b[3]),
                ]
            });
        if let (Some(own), Some(edges)) = (own, edges) {
            let change = self.screens.ui().drop_at(name, to(own, edges));
            self.ask_monitors(Some(change), cx);
        }
    }
}
