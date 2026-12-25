//! What a key does, read as derisk reads a chord.

/// What pressing a chord may set off.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Pressed {
    /// Enter, or Ctrl with a letter that a terminal takes for it.
    Enter,
    /// Ctrl+Enter, which sends a message from any of its fields.
    Send,
    /// Ctrl+O, with which a shell runs the line it has.
    Run,
    /// Space, which presses a focused button.
    Space,
    Delete,
    Backspace,
    /// A key that types this.
    Types(char),
    Other,
}

impl Pressed {
    /// Reads `chord`, such as `ctrl+shift+m`. derisk ignores case and the
    /// spaces around each part, and a chord may be all in a step's key name.
    pub(super) fn of(chord: &str) -> Self {
        let chord = chord.to_ascii_lowercase();
        // `ctrl++` is Ctrl with the plus key.
        let (held, key) = match chord.strip_suffix('+') {
            Some(held) => (held, "+"),
            None => chord.rsplit_once('+').unwrap_or(("", &chord)),
        };
        let mut held = held.split('+').map(str::trim);
        let ctrl = held.clone().any(|m| matches!(m, "ctrl" | "control"));
        let plain = held.all(|m| matches!(m, "" | "shift"));
        match key.trim() {
            "enter" | "return" | "kp_enter" | "linefeed" if ctrl => Self::Send,
            "enter" | "return" | "kp_enter" | "linefeed" => Self::Enter,
            "m" | "j" if ctrl => Self::Enter,
            "o" if ctrl => Self::Run,
            "space" => Self::Space,
            // The characters are what derisk presses these keys for, too.
            "delete" | "del" | "\u{7f}" => Self::Delete,
            "backspace" | "\u{8}" => Self::Backspace,
            key => match key.chars().next() {
                Some(c) if plain && key.len() == c.len_utf8() => Self::Types(c),
                _ => Self::Other,
            },
        }
    }

    /// Does to `line`, what was typed since the last Enter, what it does to
    /// the text on the screen.
    pub(super) fn edit(self, line: &mut String) {
        match self {
            Self::Enter | Self::Send | Self::Run => line.clear(),
            Self::Space => line.push(' '),
            Self::Types(c) => line.push(c),
            Self::Backspace => drop(line.pop()),
            Self::Delete | Self::Other => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Pressed;

    #[test]
    fn every_spelling_of_a_key_is_that_key() {
        for (chords, pressed) in [
            (
                &["enter", "Return", " shift+ENTER ", "Ctrl+M", "control + j"][..],
                Pressed::Enter,
            ),
            (&["ctrl+enter", "Control+Shift+Return"], Pressed::Send),
            (&["space", "Space", "shift+space"], Pressed::Space),
            (
                &["delete", "Del", "shift+delete", "\u{7f}"],
                Pressed::Delete,
            ),
            (&["ctrl+o"], Pressed::Run),
            (&["m", "M", "shift+m"], Pressed::Types('m')),
            (&["+", "shift++"], Pressed::Types('+')),
            (
                &["ctrl++", "alt+m", "ctrl+s", "f5", "tab", ""],
                Pressed::Other,
            ),
        ] {
            for chord in chords {
                assert_eq!(Pressed::of(chord), pressed, "{chord:?}");
            }
        }
    }

    #[test]
    fn keys_write_the_line_as_text_does() {
        let mut line = "x".to_owned();
        for chord in ["backspace", "r", "m", "space", "ctrl+s", "a"] {
            Pressed::of(chord).edit(&mut line);
        }
        assert_eq!(line, "rm a");
        Pressed::of("ctrl+m").edit(&mut line);
        assert_eq!(line, "");
    }
}
