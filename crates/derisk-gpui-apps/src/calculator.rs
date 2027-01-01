//! The Calculator as a GPUI view.
//!
//! The arithmetic, history and keypad come from `derisk-calculator`, so
//! this only draws.

use derisk_calculator::{CalculatorApp, evaluate, format_number};
use derisk_words::t;
use gpui::{
    Context, Entity, Focusable as _, IntoElement, ParentElement, Render, Styled, Subscription,
    Window, div, prelude::*, px,
};
use mcsapi_components_gpui::{HanFonts, Input, Measure, ScrollArea, TextInput, Tokens};

use derisk_gpui_kit::{RightClick, menus::Menus, theme::DesktopTheme};

mod history;
mod keypad;
mod menus;

/// The Calculator window's root view.
pub struct Calculator {
    app: CalculatorApp,
    input: Entity<TextInput>,
    right_click: RightClick,
    _subscriptions: [Subscription; 3],
}

impl Calculator {
    /// A calculator with an empty expression, focused for typing.
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| TextInput::new(cx).placeholder("2 × (3 + 4)"));
        // Typing goes to the field; the model follows it so the preview and
        // the keypad see what was typed.
        let edits = cx.observe(&input, |this: &mut Self, input, cx| {
            let text = input.read(cx).text();
            if text != this.app.input {
                text.clone_into(&mut this.app.input);
                cx.notify();
            }
        });
        // Enter submits. The field binds Enter to its own action, which
        // gpui dispatches instead of key listeners, so catch the keystroke
        // before bindings are matched. This process has only this window.
        let this = cx.entity().downgrade();
        let enter = cx.intercept_keystrokes(move |event, _, cx| {
            if event.keystroke.key == "enter" && !event.keystroke.modifiers.modified() {
                let _ = this.update(cx, |this, cx| {
                    this.app.submit();
                    this.sync(cx);
                });
                cx.stop_propagation();
            }
        });
        let keyboard = Menus::keep_keyboard(input.focus_handle(cx), window, cx);
        // Wayland's xdg_toplevel title, which the shell shows in its top bar.
        window.set_window_title(t!("Calculator"));
        Self {
            app: CalculatorApp::default(),
            input,
            right_click: RightClick::default(),
            _subscriptions: [edits, enter, keyboard],
        }
    }

    /// Applies a keypad key, then shows the model's expression in the field.
    fn press(&mut self, key: &str, cx: &mut Context<Self>) {
        self.app.press(key);
        self.sync(cx);
    }

    fn sync(&mut self, cx: &mut Context<Self>) {
        let text = self.app.input.clone();
        self.input.update(cx, |input, cx| {
            if input.text() != text {
                input.set_text(text, cx);
            }
        });
        cx.notify();
    }

    fn preview(&self) -> (String, bool) {
        match self.app.error() {
            Some(error) => (error.to_string(), true),
            None => match evaluate(&self.app.input, self.app.ans()) {
                Ok(value) => (format!("= {}", format_number(value)), false),
                Err(_) => (String::new(), false),
            },
        }
    }
}

/// Below this width the history moves from beside the keypad to under it.
const NARROW: f32 = 560.0;

impl Render for Calculator {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = Tokens::get(cx);
        let fonts = cx
            .try_global::<DesktopTheme>()
            .map_or_default(|theme| theme.0.fonts.clone());
        let (preview, is_error) = self.preview();
        let narrow = window.viewport_size().width < px(NARROW);
        let display = div()
            .flex()
            .flex_col()
            .gap(Measure::space(4.0))
            .child(Input::new(&self.input))
            .child(
                // An error is longer than the field in a small window.
                ScrollArea::across("preview")
                    .bar_outside(10.0)
                    .h(Measure::control(26.0))
                    .text_size(Measure::text(18.0))
                    .text_color(if is_error {
                        t.destructive
                    } else {
                        t.foreground
                    })
                    .child(
                        div()
                            .ml_auto()
                            .flex_none()
                            .whitespace_nowrap()
                            .child(preview),
                    ),
            );

        let keypad = Self::keypad(&t, cx);
        let history = self.history(&t, cx);

        // Scrolls in a short window, by how much taller its direct child is.
        let page = ScrollArea::down("calculator").gap(Measure::space(14.0));
        let calculator = div()
            .flex()
            .flex_col()
            .gap(Measure::space(14.0))
            .child(display)
            .child(keypad);
        let page = if narrow {
            // A phone has no width for a side column; the history goes
            // under the keypad instead, a few lines tall.
            page.p(Measure::space(12.0))
                .child(calculator.flex_1())
                .child(history.h(Measure::control(168.0)).flex_none())
        } else {
            let row = div().flex().flex_1().gap(Measure::space(14.0));
            page.px(Measure::space(32.0))
                .py(Measure::space(28.0))
                .child(
                    row.child(calculator.flex_1().min_w_0().max_w(px(560.0)))
                        // Laid over its column, so the keys alone set the height.
                        .child(
                            div()
                                .relative()
                                .w(px(260.0))
                                .flex_none()
                                .child(history.absolute().inset_0()),
                        ),
                )
        };
        let root = HanFonts::apply(div(), cx)
            .size_full()
            .flex()
            .flex_col()
            .bg(t.background)
            .text_color(t.foreground)
            .font_family(fonts.sans.clone())
            .text_size(px(fonts.size))
            .line_height(Measure::leading());
        let page = div().flex_1().min_h_0().flex().child(page);
        let home = self.input.focus_handle(cx);
        Self::with_actions(root, cx)
            .child(self.menus(cx))
            .child(RightClick::on(page, &home, cx))
            .children(self.right_click.menu())
    }
}
