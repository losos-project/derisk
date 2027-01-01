//! The rows for the typed text, and the order the palette lists them in.

use derisk_plugin::palette::Category;
use derisk_words::t;

use super::{entry::Entry, query::prefer_assistant};
use derisk_actions::action::Action;

/// The rows for the typed text, by where they go.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Rows {
    /// The assistant's reading of the text.
    pub ask: Option<Entry>,
    /// Above the catalog's matches.
    pub top: Vec<Entry>,
    /// Below them.
    pub bottom: Vec<Entry>,
    /// Whether a language model takes what the assistant's rules don't
    /// follow ([`Rows::offer_model`]), so its row is offered like one the
    /// rules understood.
    pub model: bool,
}

impl Rows {
    /// Offers a request the assistant's rules don't follow to `model`
    /// (`derisk_ipc::model`): its row says so instead of why the rules
    /// can't, and Enter sends it.
    pub fn offer_model(&mut self, model: &str) {
        if let Some(ask) = self.ask.as_mut().filter(|a| a.actions.is_empty()) {
            ask.detail = t!("Press Enter to ask %{model}", model);
            self.model = true;
        }
    }
}

/// The rows the palette lists for `query`, in order: the assistant first
/// when the query reads like a request it understands, then the query's
/// top rows, the catalog's `hits`, the assistant otherwise (only when it
/// understood, or nothing else matched, to say why), then the query's
/// bottom rows.
///
/// The query's file rows (what the file index found) go with the catalog's
/// file rows instead, after them, and one opening a file the catalog
/// already lists is left out: the catalog's row matched by name, which
/// ranks it better than the index can.
pub fn list<'a>(
    entries: &'a [Entry],
    hits: &[usize],
    rows: &'a Rows,
    query: &str,
) -> Vec<&'a Entry> {
    let ask = rows
        .ask
        .as_ref()
        .filter(|ask| !ask.actions.is_empty() || rows.model || hits.is_empty());
    let first = ask.filter(|_| prefer_assistant(entries, hits, query));
    // A request that opens apps lists them under the assistant's row, so
    // they can be opened on their own: a sentence matches no title, so the
    // search alone would not.
    let named = first.map_or_else(Vec::new, |ask| named_apps(entries, ask));
    let listed: Vec<&Entry> = hits
        .iter()
        .filter(|i| !named.contains(i))
        .map(|&i| &entries[i])
        .collect();
    let (found, bottom): (Vec<&Entry>, Vec<&Entry>) = rows
        .bottom
        .iter()
        .partition(|e| e.category == Category::File);
    let found = found.into_iter().filter(|f| {
        !listed
            .iter()
            .any(|e| e.category == Category::File && e.actions == f.actions)
    });
    // The catalog's hits come grouped by category, so its file rows are
    // together; with none, the found files go after every hit.
    let files_end = listed
        .iter()
        .rposition(|e| e.category == Category::File)
        .map_or(listed.len(), |i| i + 1);
    first
        .into_iter()
        .chain(named.iter().map(|&i| &entries[i]))
        .chain(&rows.top)
        .chain(listed[..files_end].iter().copied())
        .chain(found)
        .chain(listed[files_end..].iter().copied())
        .chain(ask.filter(|_| first.is_none()))
        .chain(bottom)
        .collect()
}

/// Indices of the app entries that `ask`'s steps open, in step order.
fn named_apps(entries: &[Entry], ask: &Entry) -> Vec<usize> {
    let mut named = Vec::new();
    for action in &ask.actions {
        let Action::Launch { app } = action else {
            continue;
        };
        let found = entries
            .iter()
            .position(|e| e.category == Category::App && opens(e, app));
        if let Some(i) = found.filter(|i| !named.contains(i)) {
            named.push(i);
        }
    }
    named
}

/// Whether an app entry is the app the assistant calls `name`: its ID, the
/// ID's last segment (`files`), or its title, as the host resolves it.
fn opens(entry: &Entry, name: &str) -> bool {
    let name = name.trim().to_lowercase();
    let title = entry.title.to_lowercase();
    title == name
        || title.replace(' ', "") == name
        || entry.actions.iter().any(|a| match a {
            Action::Launch { app } => {
                let id = app.to_lowercase();
                let id = id.strip_suffix(".desktop").unwrap_or(&id);
                id == name || id.rsplit('.').next() == Some(name.as_str())
            }
            _ => false,
        })
}
