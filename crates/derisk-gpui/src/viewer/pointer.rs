//! Moving around in a picture: zooming, and dragging it.

use derisk_viewer::{Axis, Zoom};
use gpui::{
    Context, MouseDownEvent, MouseMoveEvent, Pixels, Point, ScrollDelta, ScrollWheelEvent, Window,
    point, px,
};

use super::{Shown, Viewer};

/// Where the pointer took hold of the picture, and how far it was scrolled.
#[derive(Clone, Copy)]
pub(super) struct Grab {
    at: Point<Pixels>,
    offset: Point<Pixels>,
}

impl Viewer {
    /// Pixels a touchpad scrolls for one step closer.
    const PIXELS_A_STEP: f32 = 40.0;

    /// The picture's size in the window's pixels at its actual size: one of
    /// the screen's for each of its own, whatever the screen's scale.
    pub(super) fn actual(&self, window: &Window) -> Option<[f32; 2]> {
        let Shown::Picture(picture) = &self.shown else {
            return None;
        };
        Some(picture.size.map(|side| side / window.scale_factor()))
    }

    /// The scale the picture is drawn at now.
    pub(super) fn scale(&self, window: &Window) -> Option<f32> {
        let room = self.scroll.bounds().size;
        let room = [room.width, room.height].map(f32::from);
        Some(self.zoom.scale(self.actual(window)?, room))
    }

    /// Zooms so that what is in the middle of the window stays there.
    pub(super) fn zoom_to(&mut self, zoom: Zoom, window: &Window, cx: &mut Context<Self>) {
        self.zoom_at(zoom, self.scroll.bounds().center(), window, cx);
    }

    /// Goes `steps` closer, or further when negative, around the middle.
    pub(super) fn closer(&mut self, steps: f32, window: &Window, cx: &mut Context<Self>) {
        if let Some(scale) = self.scale(window) {
            self.zoom_to(Zoom::stepped(scale, steps), window, cx);
        }
    }

    /// Zooms so that what is under `at` stays there.
    fn zoom_at(&mut self, zoom: Zoom, at: Point<Pixels>, window: &Window, cx: &mut Context<Self>) {
        let (Some(actual), Some(before)) = (self.actual(window), self.scale(window)) else {
            return;
        };
        self.zoom = zoom;
        let after = self.scale(window).unwrap_or(before);
        let bounds = self.scroll.bounds();
        let (at, offset) = (at - bounds.origin, self.scroll.offset());
        let along = |room: Pixels, offset: Pixels, at: Pixels, length: f32| {
            let axis = Axis {
                room: room.into(),
                offset: offset.into(),
            };
            px(axis.zoomed(at.into(), length * before, length * after))
        };
        self.scroll.set_offset(point(
            along(bounds.size.width, offset.x, at.x, actual[0]),
            along(bounds.size.height, offset.y, at.y, actual[1]),
        ));
        self.grab = None;
        cx.notify();
    }

    /// Ctrl and the wheel zoom around the pointer; the wheel alone scrolls.
    pub(super) fn wheel(
        &mut self,
        event: &ScrollWheelEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !event.modifiers.control {
            return;
        }
        cx.stop_propagation();
        let steps = match event.delta {
            ScrollDelta::Lines(lines) => lines.y.clamp(-1.0, 1.0),
            ScrollDelta::Pixels(pixels) => f32::from(pixels.y) / Self::PIXELS_A_STEP,
        };
        if let Some(scale) = self.scale(window) {
            self.zoom_at(Zoom::stepped(scale, steps), event.position, window, cx);
        }
    }

    pub(super) fn take_hold(&mut self, event: &MouseDownEvent) {
        self.grab = Some(Grab {
            at: event.position,
            offset: self.scroll.offset(),
        });
    }

    pub(super) fn drag(&mut self, event: &MouseMoveEvent, window: &Window, cx: &mut Context<Self>) {
        let (Some(grab), Some(actual)) = (self.grab, self.actual(window)) else {
            return;
        };
        // The button can come up over another window, which tells only that one.
        if !event.dragging() {
            self.grab = None;
            return;
        }
        let scale = self.scale(window).unwrap_or(1.0);
        let (room, to) = (
            self.scroll.bounds().size,
            grab.offset + (event.position - grab.at),
        );
        let along = |room: Pixels, to: Pixels, length: f32| {
            let axis = Axis {
                room: room.into(),
                offset: 0.0,
            };
            px(axis.within(to.into(), length * scale))
        };
        self.scroll.set_offset(point(
            along(room.width, to.x, actual[0]),
            along(room.height, to.y, actual[1]),
        ));
        cx.notify();
    }
}
