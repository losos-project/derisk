//! The focused window's title on the bar: its icon, machine and name.

use derisk_bar::{Drag, Focused, Press};
use derisk_nearest::Nearest;
use gpui::{
    AnyElement, Context, InteractiveElement as _, IntoElement, MouseButton, MouseDownEvent,
    ParentElement, Role, StatefulInteractiveElement as _, Styled, div, img, px,
};
use mcsapi_components_gpui::Measure;

use super::{Bar, look::Look, parts::pill, spots::TITLE};

impl Bar {
    /// The window's icon, machine and title: the handle it is moved by.
    pub(super) fn title(
        &self,
        focused: &Focused,
        look: &Look,
        width: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let window = focused.window;
        let side = look.app_icon();
        let icon = focused.icon.as_ref().map(|path| {
            img(std::path::PathBuf::from(path))
                .flex_none()
                .size(px(side))
        });
        let machine = focused
            .machine
            .as_ref()
            .map(|machine| pill(machine.name.clone(), machine.rgb));
        // What is left of the bar after the buttons and the icon:
        // the title takes two fifths, between 80 and 480.
        let used = 10.0 + 28.0 + 12.0 + 62.0 + 12.0 + if icon.is_some() { side + 6.0 } else { 0.0 };
        let room = ((width - 10.0 - used) * 0.4).clamp(80.0, 480.0);
        div()
            .id("title")
            .role(Role::Label)
            .aria_value(focused.title.clone())
            .min_w_0()
            .overflow_hidden()
            .h_full()
            .relative()
            .ml(Measure::space(12.0))
            .flex()
            .items_center()
            .gap(Measure::space(6.0))
            .cursor_grab()
            .child(self.spots.track(TITLE))
            .children(icon)
            .children(machine)
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .text_color(look.strong)
                    .child(Self::elide(&focused.title, room, look.size)),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    if event.click_count >= 2 {
                        this.press(Press::Maximize { window }, cx);
                        return;
                    }
                    this.dragging = true;
                    this.pressed = Some(event.position);
                    let (x, y) = Self::whole(event.position);
                    this.press(
                        Press::Title {
                            drag: Drag::Start,
                            x,
                            y,
                        },
                        cx,
                    );
                }),
            )
            .into_any_element()
    }

    /// `text` cut to what fits `room` pixels at `size`, by a rule of
    /// thumb: a letter is about 0.55 of the text size wide.
    pub(crate) fn elide(text: &str, room: f32, size: f32) -> String {
        let fitting: usize = (room / (size * 0.55)).nearest();
        let max = fitting.max(1);
        if text.chars().count() <= max {
            return text.to_owned();
        }
        let mut cut: String = text.chars().take(max.saturating_sub(1)).collect();
        cut.push('…');
        cut
    }

    /// A position in the window, as the whole pixels the session takes.
    /// The panel is at the screen's top left, so they are screen positions.
    pub(super) fn whole(position: gpui::Point<gpui::Pixels>) -> (i32, i32) {
        (
            f32::from(position.x).round().nearest(),
            f32::from(position.y).round().nearest(),
        )
    }
}
