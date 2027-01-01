//! The keys, and what each looks like by what it does.

use derisk_calculator::KEYS;
use gpui::{Context, Div, ParentElement, Styled, div, prelude::*};
use mcsapi_components_gpui::{Measure, Tokens};

use super::Calculator;

impl Calculator {
    /// Every key in its rows; a press goes to the model.
    pub(super) fn keypad(t: &Tokens, cx: &mut Context<Self>) -> Div {
        let mut keypad = div().flex().flex_col().flex_1().gap(Measure::space(8.0));
        for (r, row) in KEYS.iter().enumerate() {
            let mut line = div().flex().flex_1().gap(Measure::space(8.0));
            for (c, &k) in row.iter().enumerate() {
                line = line.child(
                    key(t, r * row.len() + c, k)
                        .on_click(cx.listener(move |this, _, _, cx| this.press(k, cx))),
                );
            }
            keypad = keypad.child(line);
        }
        keypad
    }
}

/// One keypad key, drawn from the tokens by what it does: digits on the secondary fill, operators on the
/// field's, C in the destructive colour, = the one key in the accent.
fn key(t: &Tokens, index: usize, key: &'static str) -> gpui::Stateful<gpui::Div> {
    let digit = key == "." || key == "ans" || key.chars().all(|c| c.is_ascii_digit());
    let (fill, ink) = match key {
        "=" => (t.primary, t.primary_foreground),
        "C" => (t.field, t.destructive),
        _ if digit => (t.secondary, t.foreground),
        _ => (t.field, t.foreground),
    };
    let hover = if key == "=" {
        t.primary.opacity(0.85)
    } else {
        t.hover
    };
    div()
        .id(("key", index))
        .flex_1()
        .h_full()
        .min_h(Measure::control(44.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(t.radius)
        .bg(fill)
        .text_color(ink)
        .text_size(Measure::text(20.0))
        .hover(move |style| style.bg(hover))
        .cursor_pointer()
        .child(if key == "⬅" { "⌫" } else { key })
}
