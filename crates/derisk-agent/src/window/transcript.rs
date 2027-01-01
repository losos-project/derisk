//! One message of a chat as the window draws it.

use derisk_words::t;
use gpui::{AnyElement, App, IntoElement, ParentElement, Styled as _, div, px};
use mcsapi_components_gpui::{Collapsible, Measure, Tokens};

use super::nav::Nav;
use derisk_agent_core::store::{Entry, Role};

/// One entry of a chat as a row of the transcript.
pub(super) struct Row<'a> {
    pub(super) entry: &'a Entry,
    /// Its place in the chat, which keeps the rows that fold open apart.
    pub(super) index: usize,
}

impl Row<'_> {
    pub(super) fn show(&self, cx: &App) -> AnyElement {
        let t = Tokens::get(cx);
        let Self { entry, index } = *self;
        match entry.role {
            Role::User => div()
                .flex()
                .justify_end()
                .child(
                    div()
                        .min_w_0()
                        .max_w(px(520.0))
                        .px(Measure::space(12.0))
                        .py(Measure::space(8.0))
                        .rounded(t.card_radius())
                        .bg(t.muted)
                        .child(entry.text.clone()),
                )
                .into_any_element(),
            Role::Assistant => div().child(entry.text.clone()).into_any_element(),
            Role::Tool => {
                let (name, input) = entry.text.split_once(' ').unwrap_or((&entry.text, ""));
                let name = name
                    .strip_prefix("mcp__")
                    .unwrap_or(name)
                    .replace("__", " · ");
                Collapsible::new(("tool", index), format!("⚙ {name}"))
                    .child(Nav::code(cx, input.to_owned()))
                    .into_any_element()
            }
            Role::ToolResult => {
                let first = entry.text.lines().next().unwrap_or_default();
                Collapsible::new(
                    ("result", index),
                    t!("result · %{cut}", cut = Self::cut(first, 80)),
                )
                .child(Nav::code(cx, entry.text.clone()))
                .into_any_element()
            }
            Role::Status => Nav::small_note(cx, entry.text.clone()).into_any_element(),
            Role::Error => div()
                .text_color(t.destructive)
                .child(entry.text.clone())
                .into_any_element(),
        }
    }

    /// `text` cut to `chars` characters, with an ellipsis when it was cut.
    fn cut(text: &str, chars: usize) -> String {
        if text.chars().count() > chars {
            format!("{}…", text.chars().take(chars).collect::<String>())
        } else {
            text.to_owned()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Row;

    #[test]
    fn long_lines_are_cut_with_an_ellipsis() {
        assert_eq!(Row::cut("abcdef", 3), "abc…");
        assert_eq!(Row::cut("abc", 3), "abc");
    }
}
