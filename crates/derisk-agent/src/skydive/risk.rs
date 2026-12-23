//! Steps the person has to allow first: what sends something to someone,
//! deletes something, or costs money.

use serde_json::Value;

use crate::skydive::{glance::Glance, protocol::SkydiveStep};

/// What to look for before a step.
pub(super) struct Risk;

impl Risk {
    /// Words on a button that does it.
    const WORDS: [&str; 17] = [
        "send",
        "publish",
        "post",
        "tweet",
        "submit",
        "pay",
        "buy",
        "purchase",
        "donate",
        "checkout",
        "delete",
        "remove",
        "erase",
        "wipe",
        "discard",
        "uninstall",
        "unsubscribe",
    ];
    /// The same in more than one word.
    const PHRASES: [&str; 8] = [
        "place order",
        "order now",
        "empty trash",
        "empty bin",
        "factory reset",
        "format disk",
        "format drive",
        "check out",
    ];
    /// Buttons that say nothing of what they do.
    const YES: [&str; 8] = [
        "ok", "yes", "confirm", "continue", "proceed", "apply", "done", "allow",
    ];
    /// What a question that such a button answers says.
    const FINAL: [&str; 6] = [
        "delete",
        "erase",
        "permanently",
        "be undone",
        "payment",
        "uninstall",
    ];
    /// Where Enter sends what was typed.
    const MESSAGES: [&str; 7] = [
        "message", "reply", "comment", "chat", "tweet", "post", "compose",
    ];
    /// Commands that delete, or send.
    const COMMANDS: [&str; 10] = [
        "rm", "rmdir", "shred", "dd", "wipefs", "unlink", "truncate", "mail", "sendmail", "mkfs",
    ];

    /// The question to ask before `step`, if it takes one. `typed` is what
    /// was typed since the last Enter.
    pub(super) fn question(step: &SkydiveStep, now: Glance<'_>, typed: &str) -> Option<String> {
        let target = now.target(step);
        match step {
            SkydiveStep::Click { note, .. } => Self::press(target, note.as_deref(), now),
            SkydiveStep::Act { action, note, .. } if action == "click" => {
                Self::press(target, note.as_deref(), now)
            }
            SkydiveStep::Type { text, .. } if text.contains('\n') => {
                Self::enter(target, &format!("{typed}{text}"), now)
            }
            SkydiveStep::Key {
                name, modifiers, ..
            } => match name.to_ascii_lowercase().as_str() {
                "enter" | "return" if modifiers.iter().any(|m| m == "ctrl") => {
                    Some("Send this?".to_owned())
                }
                "enter" | "return" => Self::enter(target, typed, now),
                "delete" | "del" if !target.is_some_and(Self::is_field) => {
                    Some("Press Delete?".to_owned())
                }
                _ => None,
            },
            _ => None,
        }
    }

    fn press(target: Option<&Value>, note: Option<&str>, now: Glance<'_>) -> Option<String> {
        // A window's name is its title, and says nothing of what is in it.
        let named = target.filter(|e| e["role"] != "window");
        let name = named.map(|e| Self::text(e, "name")).unwrap_or_default();
        if target.is_some_and(Self::is_field) {
            return None;
        }
        let words = Self::words(&name);
        let does = words.iter().any(|w| Self::WORDS.contains(&w.as_str()))
            || Self::PHRASES.iter().any(|p| words.join(" ").contains(p));
        if does {
            return Some(format!("Press “{name}”?"));
        }
        // The name may be in another language, or missing. The model says
        // what it is after in English.
        let note = note.unwrap_or_default();
        let after = Self::words(note);
        if after
            .first()
            .is_some_and(|w| Self::WORDS.contains(&w.as_str()))
        {
            return Some(format!("{}?", note.trim_end_matches(['.', '?', '!'])));
        }
        let agrees = words.len() < 3 && words.iter().any(|w| Self::YES.contains(&w.as_str()));
        let asked = now
            .elements()
            .filter(|e| target.is_some_and(|t| t["window"] == e["window"]))
            .map(|e| Self::text(e, "name"))
            .find(|said| {
                let said = said.to_lowercase();
                Self::FINAL.iter().any(|f| said.contains(f))
            });
        asked
            .filter(|_| agrees)
            .map(|asked| format!("Press “{name}” on “{asked}”?"))
    }

    fn enter(target: Option<&Value>, typed: &str, now: Glance<'_>) -> Option<String> {
        let runs = |line: &str| {
            let words: Vec<&str> = line.split([' ', '/', ';', '|', '&']).collect();
            words.iter().any(|w| Self::COMMANDS.contains(w)) || line.contains("git push")
        };
        if let Some(line) = typed.lines().find(|line| runs(line)) {
            return Some(format!("Run “{}”?", line.trim()));
        }
        let Some(target) = target.filter(|e| e["role"] != "window") else {
            // The app does not say what the text went into.
            let typed = typed.trim();
            return (!typed.is_empty()).then(|| format!("Press Enter after “{typed}”?"));
        };
        if !Self::is_field(target) {
            return Self::press(Some(target), None, now);
        }
        let about = ["name", "description"].map(|key| Self::text(target, key).to_lowercase());
        let sends = |about: &String| Self::MESSAGES.iter().any(|m| about.contains(m));
        about
            .iter()
            .any(sends)
            .then(|| format!("Send “{}”?", typed.trim()))
    }

    fn is_field(element: &Value) -> bool {
        let role = element["role"].as_str().unwrap_or_default();
        ["input", "text_field", "editor", "document", "terminal"]
            .iter()
            .any(|field| role.contains(field))
    }

    fn text(element: &Value, key: &str) -> String {
        element[key].as_str().unwrap_or_default().trim().to_owned()
    }

    fn words(text: &str) -> Vec<String> {
        text.split(|c: char| !c.is_alphanumeric())
            .filter(|word| !word.is_empty())
            .map(str::to_lowercase)
            .collect()
    }
}

#[cfg(test)]
mod tests;
