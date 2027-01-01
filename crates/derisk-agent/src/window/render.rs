//! The window itself: three columns, or one on a phone, and the keys.

use derisk_gpui_kit::{RightClick, frame::Frame};
use derisk_words::t;
use gpui::{AnyElement, Context, IntoElement, ParentElement, Render, Styled as _, Window, div, px};
use mcsapi_components_gpui::{Button, ButtonSize, ButtonVariant, Measure, ScrollArea, Toaster};

use super::{Agent, Pane};

/// How wide the left column is.
const LEFT_WIDTH: f32 = 264.0;
/// The least width of the middle one: the columns scroll sideways under it.
const LEAST_MIDDLE: f32 = 360.0;

impl Agent {
    /// Scrolls the open chat to its end over the next frames, as what was
    /// added is only measured once it is drawn.
    pub(super) fn scroll_to_end(&mut self) {
        self.stick = 3;
    }

    /// Opens a URL or file with the desktop's handler.
    ///
    /// # Errors
    ///
    /// Returns an error when `xdg-open` cannot be run.
    pub(super) fn open_external(target: &str) -> miette::Result<()> {
        std::process::Command::new("xdg-open")
            .arg(target)
            .spawn()
            .map(|_| ())
            .map_err(|error| miette::miette!("could not run xdg-open for {target}: {error}"))
    }

    /// Sends on Enter in the composer, and closes nothing else: every other
    /// key goes to the field that has the focus.
    pub(super) fn keys(&mut self, cx: &mut Context<Self>) {
        let this = cx.entity().downgrade();
        let subscription = cx.intercept_keystrokes(move |event, window, cx| {
            let keystroke = &event.keystroke;
            if keystroke.key != "enter" {
                return;
            }
            let shift = keystroke.modifiers.shift
                && !keystroke.modifiers.control
                && !keystroke.modifiers.alt
                && !keystroke.modifiers.platform;
            if keystroke.modifiers.modified() && !shift {
                return;
            }
            let _ = this.update(cx, |this, cx| {
                use gpui::{EntityInputHandler as _, Focusable as _};
                if !this.forms.composer.focus_handle(cx).is_focused(window) {
                    return;
                }
                if shift {
                    // The field binds only a bare Enter to a line break.
                    this.forms.composer.update(cx, |input, cx| {
                        input.replace_text_in_range(None, "\n", window, cx);
                    });
                } else {
                    this.send(cx);
                }
                cx.stop_propagation();
            });
        });
        self.subscriptions.push(subscription);
    }

    fn phone_bar(&self, cx: &mut Context<Self>) -> AnyElement {
        let button = |label: &'static str, pane: Pane, cx: &mut Context<Self>| {
            Button::new(label)
                .variant(if self.pane == pane {
                    ButtonVariant::Secondary
                } else {
                    ButtonVariant::Ghost
                })
                .size(ButtonSize::Sm)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.pane = pane;
                    cx.notify();
                }))
        };
        div()
            .flex()
            .gap(Measure::space(4.0))
            .p(Measure::space(6.0))
            .child(button(t!("Projects"), Pane::Left, cx))
            .child(button(t!("Chat"), Pane::Center, cx))
            .child(button(t!("Preview"), Pane::Right, cx))
            .into_any_element()
    }
}

impl Render for Agent {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.stick > 0 {
            self.stick -= 1;
            self.chat_scroll.scroll_to_bottom();
            self.page_scroll.scroll_to_bottom();
            cx.notify();
        }
        let phone = Frame::is_phone(window);
        let width = f32::from(window.viewport_size().width);
        let body = if phone {
            let pane = match self.pane {
                Pane::Left => self.left_column(cx),
                Pane::Center => div()
                    .size_full()
                    .p(Measure::space(12.0))
                    .child(self.center(cx))
                    .into_any_element(),
                Pane::Right => self.right_side(cx),
            };
            div()
                .size_full()
                .flex()
                .flex_col()
                .child(self.phone_bar(cx))
                .child(div().flex_1().min_h_0().child(pane))
                .into_any_element()
        } else {
            let right = (width * 0.42).clamp(300.0, 720.0);
            let columns = div()
                .size_full()
                .min_w(px(LEFT_WIDTH + LEAST_MIDDLE + right))
                .flex()
                .child(
                    div()
                        .w(px(LEFT_WIDTH))
                        .flex_none()
                        .h_full()
                        .child(self.left_column(cx)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .p(Measure::space(12.0))
                        .child(self.center(cx)),
                )
                .child(
                    div()
                        .w(px(right))
                        .flex_none()
                        .h_full()
                        .child(self.right_side(cx)),
                );
            ScrollArea::both("agent-columns")
                .child(columns)
                .into_any_element()
        };
        let body = div().flex_1().min_h_0().child(body);
        self.root(cx)
            .child(self.menus(cx))
            .child(RightClick::on(body, &self.focus, cx))
            .children(self.right_click.menu())
            .child(Toaster)
    }
}
