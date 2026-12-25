//! One message of a chat as the window draws it.

use gpui::{AnyElement, App, IntoElement, ParentElement, Styled as _, div, px};
use mcsapi_components_gpui::{Collapsible, Tokens};

use super::nav::Nav;
use crate::store::{Entry, Role};

impl Entry {
    /// This entry as a row of the transcript; `index` keeps the ones that
    /// fold open apart.
    pub(super) fn show(&self, index: usize, cx: &App) -> AnyElement {
        let t = Tokens::get(cx);
        match self.role {
            Role::User => div()
                .flex()
                .justify_end()
                .child(
                    div()
                        .min_w_0()
                        .max_w(px(520.0))
                        .px(px(12.0))
                        .py(px(8.0))
                        .rounded(t.card_radius())
                        .bg(t.muted)
                        .child(self.text.clone()),
                )
                .into_any_element(),
            Role::Assistant => div().child(self.text.clone()).into_any_element(),
            Role::Tool => {
                let (name, input) = self.text.split_once(' ').unwrap_or((&self.text, ""));
                let name = name
                    .strip_prefix("mcp__")
                    .unwrap_or(name)
                    .replace("__", " · ");
                Collapsible::new(("tool", index), format!("⚙ {name}"))
                    .child(Nav::code(cx, input.to_owned()))
                    .into_any_element()
            }
            Role::ToolResult => {
                let first = self.text.lines().next().unwrap_or_default();
                Collapsible::new(
                    ("result", index),
                    format!("result · {}", Self::cut(first, 80)),
                )
                .child(Nav::code(cx, self.text.clone()))
                .into_any_element()
            }
            Role::Status => Nav::small_note(cx, self.text.clone()).into_any_element(),
            Role::Error => div()
                .text_color(t.destructive)
                .child(self.text.clone())
                .into_any_element(),
        }
    }
}

impl Entry {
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
    use crate::store::Entry;

    #[test]
    fn long_lines_are_cut_with_an_ellipsis() {
        assert_eq!(Entry::cut("abcdef", 3), "abc…");
        assert_eq!(Entry::cut("abc", 3), "abc");
    }
}
