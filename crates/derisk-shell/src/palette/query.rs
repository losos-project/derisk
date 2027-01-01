//! What the typed text searches, and what it finds.

use std::cmp::Reverse;

use derisk_plugin::palette::Category;

use super::{entry::Entry, history::History, score::score};
use derisk_actions::assistant;

/// Whether rows of `category` are commands, which `>` narrows to.
fn is_command(category: Category) -> bool {
    matches!(
        category,
        Category::AppAction
            | Category::AppCommand
            | Category::Command
            | Category::Workspace
            | Category::Session
            | Category::System
    )
}

/// A search prefix that narrows the palette.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Scope {
    /// Everything.
    All,
    /// `>`: commands only.
    Commands,
    /// `@`: open windows.
    Windows,
    /// `/` or `~`: files.
    Files,
    /// `?`: straight to the assistant.
    Ask,
}

/// Splits a leading scope character off a query.
#[must_use]
pub fn scope(query: &str) -> (Scope, &str) {
    let trimmed = query.trim_start();
    let scope = match trimmed.chars().next() {
        Some('>') => Scope::Commands,
        Some('@') => Scope::Windows,
        Some('/' | '~') => Scope::Files,
        Some('?') => Scope::Ask,
        _ => return (Scope::All, query.trim()),
    };
    // `/` and `~` stay part of a file query ("~/notes" searches for "notes").
    let rest = trimmed[1..].trim_start_matches('/').trim();
    (scope, rest)
}

fn in_scope(scope: Scope, category: Category) -> bool {
    match scope {
        Scope::All => true,
        Scope::Commands => is_command(category),
        Scope::Windows => category == Category::Window,
        Scope::Files => category == Category::File,
        Scope::Ask => false,
    }
}

/// Indices into `entries` matching `query`, best first.
///
/// Files and app actions only show once something is typed (or once picked);
/// until then it is notifications, then apps, windows and commands by use.
#[must_use]
pub fn search(entries: &[Entry], query: &str, history: &History) -> Vec<usize> {
    let (scope, query) = scope(query);
    let rank = |entry: &Entry, score: u32| match entry.category {
        Category::Notification if query.is_empty() => u32::MAX,
        // Enter opens the app of that name, but not one that only its
        // description finds.
        Category::Notification => score - score / 4,
        _ => score + history.boost(entry),
    };
    let mut hits: Vec<(u32, usize)> = entries
        .iter()
        .enumerate()
        .filter(|(_, e)| in_scope(scope, e.category))
        .filter(|(_, e)| {
            // Files and app actions are many; an empty query only lists the
            // ones picked before.
            !(query.is_empty()
                && scope == Scope::All
                && matches!(e.category, Category::File | Category::AppAction)
                && history.boost(e) == 0)
        })
        // That there are none is only said to who looks for them.
        .filter(|(_, e)| {
            !(query.is_empty() && e.category == Category::Notification && e.actions.is_empty())
        })
        .filter_map(|(i, e)| score(e, query).map(|s| (rank(e, s), i)))
        .collect();
    // Higher score first. A tie prefers a machine's app over a host app listed
    // earlier: both titles can start with the same word ("Terminal" and
    // "Terminal in flatpak"), and catalog order would hide the machine.
    // Anything still tied keeps catalog order.
    let of_machine = |i: usize| {
        entries[i]
            .keywords
            .split_whitespace()
            .any(|k| k == "machine")
    };
    hits.sort_by_key(|&(score, i)| (Reverse(score), !of_machine(i), i));
    hits.into_iter().map(|(_, i)| i).collect()
}

/// Whether the assistant should be offered first: the query reads like a
/// request (several words) and the assistant understands it, while the best
/// entry is not called that: its title has none of the words, or some are
/// neither in it nor its keywords.
#[must_use]
pub fn prefer_assistant(entries: &[Entry], hits: &[usize], query: &str) -> bool {
    let (scope, text) = scope(query);
    if scope == Scope::Ask {
        return true;
    }
    if scope != Scope::All || text.split_whitespace().count() < 2 {
        return false;
    }
    let lower = text.to_lowercase();
    let close = hits.first().is_some_and(|&i| {
        let title = entries[i].title.to_lowercase();
        let titled = |word: &str| title.contains(word);
        let keywords: Vec<_> = entries[i].keywords.split_whitespace().collect();
        let mut words = lower.split_whitespace();
        words.clone().any(titled) && words.all(|w| titled(w) || keywords.contains(&w))
    });
    !close && assistant::interpret(text).is_ok()
}
