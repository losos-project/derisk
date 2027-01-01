//! Steps the person has to allow first: what sends something to someone,
//! deletes something, or costs money.

mod keyboard;

use derisk_words::t;
use serde_json::Value;

use crate::{glance::Glance, keys::Pressed, protocol::EnhancedAssistanceStep};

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

    /// The question to ask before `step`, if it takes one. `typed` is what
    /// was typed since the last Enter.
    pub(super) fn question(
        step: &EnhancedAssistanceStep,
        now: Glance<'_>,
        typed: &str,
    ) -> Option<String> {
        let target = now.target(step);
        match step {
            EnhancedAssistanceStep::Click { note, .. } => Self::press(target, note.as_deref(), now),
            EnhancedAssistanceStep::Act { action, note, .. } if action == "click" => {
                Self::press(target, note.as_deref(), now)
            }
            EnhancedAssistanceStep::Type { text, note } => {
                Self::typing(target, note.as_deref(), typed, text, now)
            }
            EnhancedAssistanceStep::Key {
                name,
                modifiers,
                note,
            } => match Pressed::of(&EnhancedAssistanceStep::chord(modifiers, name)) {
                Pressed::Send => Some(t!("Send this?").to_owned()),
                Pressed::Enter => Self::enter(target, note.as_deref(), typed, now),
                Pressed::Run => Self::command(typed),
                Pressed::Space | Pressed::Types(_) if target.is_some_and(Self::is_control) => {
                    Self::press(target, note.as_deref(), now)
                }
                Pressed::Delete if !target.is_some_and(Self::is_field) => {
                    Some(t!("Press Delete?").to_owned())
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
            return Some(t!("Press “%{name}”?", name));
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
            .map(|asked| t!("Press “%{name}” on “%{asked}”?", name, asked))
    }

    /// Whether keys press it, rather than write in it or go to a window
    /// that does not say what is in it.
    fn is_control(element: &Value) -> bool {
        element["role"] != "window" && !Self::is_field(element)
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
