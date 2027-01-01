//! The window itself: three columns, or one on a phone, and the keys.

use derisk_gpui_kit::{RightClick, frame::Frame};
use derisk_words::t;
use gpui::{
    AnyElement, Context, Div, IntoElement, ParentElement, Render, Styled as _, Window, div, px,
};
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

    /// Shows the middle column on a phone, over the left one if it is open.
    pub(super) fn show_center(&mut self) {
        self.pane = Pane::Center;
        self.sidebar.fold();
    }

    /// What switches between the columns of a phone.
    fn switches(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let panes = [(t!("Chat"), Pane::Center), (t!("Preview"), Pane::Right)];
        let switches = panes.map(|(label, pane)| {
            let variant = if self.pane == pane {
                ButtonVariant::Secondary
            } else {
                ButtonVariant::Ghost
            };
            Button::new(label)
                .variant(variant)
                .size(ButtonSize::Sm)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.pane = pane;
                    cx.notify();
                }))
                .into_any_element()
        });
        switches.into()
    }

    /// The window of a phone: one column, and the left one as its sidebar.
    fn narrow(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let pane = match self.pane {
            Pane::Center => div()
                .size_full()
                .p(Measure::space(12.0))
                .child(self.center(cx))
                .into_any_element(),
            Pane::Right => self.right_side(cx),
        };
        let left = self.left_column(true, cx);
        let left = div().w(px(LEFT_WIDTH)).h_full().child(left);
        let switches = self.switches(cx);
        self.sidebar.at(t!("Projects"));
        let left = left.into_any_element();
        self.sidebar
            .under(&self.glyphs, left, pane, switches, window, cx)
    }

    /// The three columns of a wide window.
    fn wide(&mut self, width: f32, cx: &mut Context<Self>) -> Div {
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
                    .child(self.left_column(false, cx)),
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
        let columns = ScrollArea::both("agent-columns").child(columns);
        div().flex_1().min_h_0().child(columns)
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
        let body = if Frame::is_phone(window) {
            self.narrow(window, cx)
        } else {
            self.sidebar.fold();
            self.wide(f32::from(window.viewport_size().width), cx)
        };
        self.root(cx)
            .child(self.menus(cx))
            .child(RightClick::on(body, &self.focus, cx))
            .children(self.right_click.menu())
            .child(Toaster)
    }
}
