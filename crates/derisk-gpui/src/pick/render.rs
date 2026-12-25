//! Draws the picker and takes the keys and the pointer.

use gpui::{
    Context, CursorStyle, Hsla, InteractiveElement, IntoElement, KeyDownEvent, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, ObjectFit, ParentElement, Render, Styled,
    StyledImage, Window, div, img,
};
use mcsapi_components_gpui::Tokens;

use super::{Answer, Mode, area, hint::Hint, window::Picker};

impl Render for Picker {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = Tokens::get(cx);
        let mut root = div()
            .id("picker")
            .size_full()
            .relative()
            .track_focus(&self.focus)
            .cursor(CursorStyle::Crosshair)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, _| {
                match event.keystroke.key.as_str() {
                    "escape" => this.finish(None, window),
                    "enter" if this.pick.mode == Mode::Area => {
                        let (w, h) = this.size;
                        this.finish(
                            Some(Answer::Area {
                                x: 0,
                                y: 0,
                                width: w.max(1),
                                height: h.max(1),
                            }),
                            window,
                        );
                    }
                    _ => {}
                }
            }))
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                this.pointer = Some(event.position);
                cx.notify();
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    this.pressed = Some(event.position);
                    this.pointer = Some(event.position);
                    cx.notify();
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, event: &MouseUpEvent, window, cx| {
                    let to = this.pixel(event.position, window);
                    let answer = match this.pick.mode {
                        Mode::Color => Answer::Point { x: to.0, y: to.1 },
                        Mode::Area => {
                            let Some(pressed) = this.pressed.take() else {
                                return;
                            };
                            // A click is not a drag: it would share a
                            // single pixel, which nobody means to.
                            let moved = event.position - pressed;
                            if f32::from(moved.x).abs() < 4.0 || f32::from(moved.y).abs() < 4.0 {
                                cx.notify();
                                return;
                            }
                            area(this.pixel(pressed, window), to)
                        }
                    };
                    this.finish(Some(answer), window);
                }),
            )
            .child(
                img(self.pick.image.as_path())
                    .absolute()
                    .size_full()
                    .object_fit(ObjectFit::Fill),
            );

        // The area being dragged over, outlined in the accent color.
        if self.pick.mode == Mode::Area
            && let (Some(from), Some(to)) = (self.pressed, self.pointer)
        {
            let left = from.x.min(to.x);
            let top = from.y.min(to.y);
            root = root.child(
                div()
                    .absolute()
                    .left(left)
                    .top(top)
                    .w(from.x.max(to.x) - left)
                    .h(from.y.max(to.y) - top)
                    .border_2()
                    .border_color(t.primary)
                    .bg(Hsla {
                        a: 0.12,
                        ..t.primary
                    }),
            );
        }

        // The color under the pointer, beside it.
        if self.pick.mode == Mode::Color
            && let Some(at) = self.pointer
            && let Some(color) = self.color(at, window)
        {
            root = root.child(Hint::color(&t, at, window.viewport_size(), color));
        }

        root.child(Hint::banner(&t, self.pick.banner()))
    }
}
