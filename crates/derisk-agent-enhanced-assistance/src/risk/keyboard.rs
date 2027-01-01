//! Steps on the keyboard, which act on whatever has the focus.

use derisk_words::t;
use serde_json::Value;

use super::Risk;
use crate::glance::Glance;

impl Risk {
    /// Where Enter sends what was typed.
    const MESSAGES: [&str; 7] = [
        "message", "reply", "comment", "chat", "tweet", "post", "compose",
    ];
    /// Commands that delete, or send.
    const COMMANDS: [&str; 10] = [
        "rm", "rmdir", "shred", "dd", "wipefs", "unlink", "truncate", "mail", "sendmail", "mkfs",
    ];
    /// What Enter is in a text. A keyboard types both with that key.
    pub(crate) const LINE_ENDS: [char; 2] = ['\n', '\r'];

    /// Text presses a focused button as keys do, and Enter where it has a
    /// line end.
    pub(super) fn typing(
        target: Option<&Value>,
        note: Option<&str>,
        typed: &str,
        text: &str,
        now: Glance<'_>,
    ) -> Option<String> {
        if target.is_some_and(Self::is_control)
            && let Some(question) = Self::press(target, note, now)
        {
            return Some(question);
        }
        if text.contains(Self::LINE_ENDS)
            && let Some(question) = Self::enter(target, note, &format!("{typed}{text}"), now)
        {
            return Some(question);
        }
        // After a tab the focus is where nobody has looked, and any other
        // control character is a key such as Delete.
        let blind = text
            .split_once('\t')
            .is_some_and(|(_, then)| then.contains([' ', '\n', '\r']));
        let key = |c: char| c.is_control() && !['\t', '\n', '\r'].contains(&c);
        (blind || text.contains(key)).then(|| t!("Type “%{text}”?", text = text.escape_debug()))
    }

    pub(super) fn enter(
        target: Option<&Value>,
        note: Option<&str>,
        typed: &str,
        now: Glance<'_>,
    ) -> Option<String> {
        if let Some(question) = Self::command(typed) {
            return Some(question);
        }
        let Some(target) = target.filter(|e| e["role"] != "window") else {
            // The app does not say what the text went into.
            let typed = typed.trim();
            return (!typed.is_empty()).then(|| t!("Press Enter after “%{typed}”?", typed));
        };
        if Self::is_control(target) {
            return Self::press(Some(target), note, now);
        }
        let about = ["name", "description"].map(|key| Self::text(target, key).to_lowercase());
        let sends = |about: &String| Self::MESSAGES.iter().any(|m| about.contains(m));
        about
            .iter()
            .any(sends)
            .then(|| t!("Send “%{typed}”?", typed = typed.trim()))
    }

    /// The question before a line of `typed` runs that is such a command.
    pub(super) fn command(typed: &str) -> Option<String> {
        let runs = |line: &&str| {
            let mut words = line.split([' ', '\t', '/', ';', '|', '&']);
            words.any(|w| Self::COMMANDS.contains(&w)) || line.contains("git push")
        };
        let line = typed.split(Self::LINE_ENDS).find(runs)?;
        Some(t!("Run “%{line}”?", line = line.trim()))
    }
}
