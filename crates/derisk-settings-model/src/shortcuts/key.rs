//! Key names, as shortcuts are written with them.

use std::fmt;

/// A key, independent of keyboard layout.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum KeyName {
    /// A letter, lowercase.
    Letter(char),
    /// A digit 0–9.
    Digit(u8),
    /// Enter or Return.
    Enter,
    /// Tab.
    Tab,
    /// Escape.
    Escape,
    /// The space bar.
    Space,
    /// Left arrow.
    Left,
    /// Right arrow.
    Right,
    /// Up arrow.
    Up,
    /// Down arrow.
    Down,
    /// `/`, which with Shift is `?` on most layouts.
    Slash,
    /// `,`.
    Comma,
    /// `.`.
    Period,
    /// `-`.
    Minus,
    /// `=`.
    Equal,
    /// Backspace.
    Backspace,
    /// Delete.
    Delete,
    /// Home.
    Home,
    /// End.
    End,
    /// Page Up.
    PageUp,
    /// Page Down.
    PageDown,
    /// Print Screen.
    Print,
    /// F1–F12.
    Function(u8),
}

impl KeyName {
    /// Whether the key never types text, so it may start a shortcut without
    /// a modifier (Print, F1…F12) and no app loses a character to it.
    #[must_use]
    pub fn types_nothing(self) -> bool {
        matches!(self, Self::Print | Self::Function(_))
    }

    pub(super) fn parse(text: &str) -> Option<Self> {
        Some(match text.to_ascii_lowercase().as_str() {
            "enter" | "return" => Self::Enter,
            "tab" => Self::Tab,
            "escape" | "esc" => Self::Escape,
            "space" => Self::Space,
            "left" => Self::Left,
            "right" => Self::Right,
            "up" => Self::Up,
            "down" => Self::Down,
            "/" | "slash" => Self::Slash,
            "," | "comma" => Self::Comma,
            "." | "period" => Self::Period,
            "-" | "minus" => Self::Minus,
            "=" | "equal" => Self::Equal,
            "backspace" => Self::Backspace,
            "delete" | "del" => Self::Delete,
            "home" => Self::Home,
            "end" => Self::End,
            "pageup" => Self::PageUp,
            "pagedown" => Self::PageDown,
            "print" | "printscreen" => Self::Print,
            k => {
                let mut chars = k.chars();
                match (chars.next(), chars.next()) {
                    (Some(c @ 'a'..='z'), None) => Self::Letter(c),
                    (Some(c @ '0'..='9'), None) => Self::Digit(c as u8 - b'0'),
                    (Some('f'), Some(_)) => match k[1..].parse() {
                        Ok(n @ 1..=12) => Self::Function(n),
                        _ => return None,
                    },
                    _ => return None,
                }
            }
        })
    }
}

impl fmt::Display for KeyName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Letter(c) => write!(f, "{}", c.to_ascii_uppercase()),
            Self::Digit(d) => write!(f, "{d}"),
            Self::Function(n) => write!(f, "F{n}"),
            other => f.write_str(match other {
                Self::Enter => "Enter",
                Self::Tab => "Tab",
                Self::Escape => "Escape",
                Self::Space => "Space",
                Self::Left => "Left",
                Self::Right => "Right",
                Self::Up => "Up",
                Self::Down => "Down",
                Self::Slash => "/",
                Self::Comma => ",",
                Self::Period => ".",
                Self::Minus => "-",
                Self::Equal => "=",
                Self::Backspace => "Backspace",
                Self::Delete => "Delete",
                Self::Home => "Home",
                Self::End => "End",
                Self::PageUp => "PageUp",
                Self::PageDown => "PageDown",
                Self::Print => "Print",
                Self::Letter(_) | Self::Digit(_) | Self::Function(_) => unreachable!(),
            }),
        }
    }
}
