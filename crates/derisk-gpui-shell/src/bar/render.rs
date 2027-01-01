//! Putting the bar together.

use derisk_bar::{Drag, Press};
use derisk_words::t;
use gpui::{
    Context, DispatchPhase, InteractiveElement as _, IntoElement, MouseExitEvent, MouseMoveEvent,
    MouseUpEvent, ParentElement, Render, Role, Styled, Window, canvas, div, px,
};

use mcsapi_components_gpui::{HanFonts, Measure};
use mcsapi_theme::Color;

use super::{Bar, look::Look, spots::TITLE};
use derisk_gpui_kit::say::Named;

/// How far, in pixels, a press on the title may move and still be a click.
const CLICK: f32 = 4.0;

impl Render for Bar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let size = window.viewport_size();
        let mut look = Look::new(self.content.focused.is_some(), f32::from(size.height), cx);
        if let Some([r, g, b]) = self.content.seen {
            look = look.over(Color::rgb(r, g, b));
        }
        self.icons.draw(Look::color(look.ink), &self.content.chips);
        self.icons.forget(window, cx);
        self.follow_halves(window, cx);
        self.status.follow(
            self.icons.items().len() + 1 + self.content.chips.len(),
            window,
            cx,
        );
        let view = cx.entity();
        // The drag goes on after the pointer leaves the bar, so it is
        // followed here, over the whole window, not on the title.
        let follow = canvas(
            |_, _, _| (),
            move |_, (), window, _| {
                let moved = view.clone();
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                    if phase == DispatchPhase::Bubble {
                        let (x, y) = Self::whole(event.position);
                        moved.update(cx, |this, cx| {
                            this.point(true, cx);
                            this.drag(Drag::Move, (x, y), window, cx);
                        });
                    }
                });
                // Not by what is under the pointer: GPUI keeps its last
                // place when it leaves the window.
                let left = view.clone();
                window.on_mouse_event(move |_: &MouseExitEvent, phase, _, cx| {
                    if phase == DispatchPhase::Bubble {
                        left.update(cx, |this, cx| this.point(false, cx));
                    }
                });
                let released = view.clone();
                window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                    if phase == DispatchPhase::Bubble {
                        let (x, y) = Self::whole(event.position);
                        released.update(cx, |this, cx| {
                            this.click(event.position, window, cx);
                            this.drag(Drag::End, (x, y), window, cx);
                        });
                    }
                });
            },
        )
        .absolute()
        .size_full();
        HanFonts::apply(div(), cx)
            .id("bar")
            .named(Role::Toolbar, t!("Top bar"))
            .size_full()
            .flex()
            .flex_row()
            .items_center()
            .px(Measure::space(10.0))
            .bg(look.fill)
            .text_color(look.ink)
            .font_family(look.font.clone())
            .text_size(px(look.size))
            .child(follow)
            .children(self.row(&look, f32::from(size.width), window, cx))
    }
}

impl Bar {
    /// Follows a drag of the title: a step of it, if one is on.
    fn drag(&mut self, drag: Drag, at: (i32, i32), _: &Window, cx: &mut Context<Self>) {
        if !self.dragging {
            return;
        }
        self.dragging = drag != Drag::End;
        let (x, y) = at;
        self.press(Press::Title { drag, x, y }, cx);
    }

    /// A press on the title that did not move is a click: it opens the
    /// app's menu, which the window's title names.
    fn click(&mut self, at: gpui::Point<gpui::Pixels>, window: &Window, cx: &mut Context<Self>) {
        let Some(from) = self.pressed.take().filter(|_| self.dragging) else {
            return;
        };
        let moved = f32::from(at.x - from.x).hypot(f32::from(at.y - from.y));
        let (Some(menu), Some(focused)) =
            (self.content.app_menu.clone(), self.content.focused.as_ref())
        else {
            return;
        };
        if moved < CLICK {
            // Under the title, with the bar's padding above and below.
            let title = self.spots.bounds(TITLE);
            let anchor = gpui::Bounds::new(
                gpui::point(title.left(), title.top() + px(2.0)),
                gpui::size(title.size.width, title.size.height - px(4.0)),
            );
            self.open_own(focused.window, (TITLE, &menu), anchor, window, cx);
        }
    }
}
