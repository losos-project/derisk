//! The open windows as the language model reads them. Their names and titles
//! are the apps' own words, so they are cleaned and marked as such.

use std::fmt::{self, Write as _};

use super::Tool;
use crate::ipc::{State, UNTRUSTED_TEXT};
use derisk_desktop::apps::Apps;

/// Text an app wrote, shown as one short line that stays inside the double
/// quotes it is put in.
struct AppText<'a>(&'a str);

impl AppText<'_> {
    /// The most characters of it the model reads.
    const LONGEST: usize = 120;

    /// Whether `c` takes no space on screen or changes the direction of the
    /// text around it, so the person would not see what the model reads.
    fn is_hidden(c: char) -> bool {
        matches!(
            c,
            '\u{ad}'
                | '\u{200b}'..='\u{200f}'
                | '\u{202a}'..='\u{202e}'
                | '\u{2060}'..='\u{206f}'
                | '\u{feff}'
                | '\u{e0000}'..='\u{e007f}'
        )
    }
}

impl fmt::Display for AppText<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut shown = 0;
        let mut gap = false;
        for c in self.0.chars().filter(|c| !Self::is_hidden(*c)) {
            if c.is_whitespace() || c.is_control() {
                gap = shown > 0;
                continue;
            }
            if shown + usize::from(gap) >= Self::LONGEST {
                return f.write_char('…');
            }
            if std::mem::take(&mut gap) {
                f.write_char(' ')?;
                shown += 1;
            }
            f.write_char(if c == '"' { '\'' } else { c })?;
            shown += 1;
        }
        Ok(())
    }
}

impl Tool {
    /// What `open_app` tells the model once the app's window is there.
    #[must_use]
    pub fn opened(app: &str, window: u64, title: &str) -> String {
        let title = AppText(title);
        format!("Opened {app} as window {window}, \"{title}\". {UNTRUSTED_TEXT}")
    }
}

/// The desktop as `get_desktop` tells it: a line per window under its
/// workspace. Small models read this more reliably than the agent
/// protocol's JSON, and it is a fraction of the size.
#[must_use]
pub fn describe(state: &State, apps: &Apps) -> String {
    let mut text = String::new();
    for &n in &state.workspaces {
        let shown = if n == state.active_workspace {
            " (showing)"
        } else {
            ""
        };
        let _ = writeln!(text, "Workspace {n}{shown}:");
        let mut any = false;
        for w in state.windows.iter().filter(|w| w.workspace == n) {
            any = true;
            let name = AppText(&apps.look(&w.app_id).name).to_string();
            let mut notes = Vec::new();
            if w.focused {
                notes.push("focused");
            }
            if w.minimized {
                notes.push("minimized");
            }
            let notes = if notes.is_empty() {
                String::new()
            } else {
                format!(", {}", notes.join(", "))
            };
            let title = AppText(&w.title);
            let _ = writeln!(text, "  window {}: {name}, \"{title}\"{notes}", w.id);
        }
        if !any {
            text.push_str("  no windows\n");
        }
    }
    if state.showing.overview {
        text.push_str("The overview is showing.\n");
    }
    if !state.windows.is_empty() {
        let _ = writeln!(text, "{UNTRUSTED_TEXT}");
    }
    text
}
