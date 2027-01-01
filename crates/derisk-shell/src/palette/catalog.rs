//! The rows the plugins answered, kept until what they read changes.

use derisk_plugin::palette::{Category, File, Hook, Input, Plugins, Position, View};

use super::{
    entry::{Can, Entry},
    listing::Rows,
    query::{Scope, scope},
};

/// Where rows of `category` sit in the catalog, which breaks ties between
/// equal scores: apps, windows, menus and commands, workspaces, the
/// session, the system, then the many rows that only show once typed for.
fn catalog_order(category: Category) -> u8 {
    match category {
        Category::App => 0,
        Category::Window => 1,
        Category::AppCommand => 2,
        Category::Command => 3,
        Category::Workspace => 4,
        Category::Session => 5,
        Category::System | Category::Notification => 6,
        Category::Tab => 7,
        Category::AppAction | Category::Setting | Category::Extension => 8,
        Category::File => 9,
        Category::Ask | Category::Web | Category::Agent => 10,
    }
}

/// What one plugin last answered, and from what.
#[derive(Debug, Default)]
struct Answer {
    /// The view it was asked with, files left out.
    view: Option<View>,
    /// [`Catalog::files_generation`] then, if it reads files.
    files: Option<u64>,
    rows: Vec<Entry>,
}

/// The palette's rows, kept between frames: each plugin is asked again
/// only when a part of the desktop it reads has changed, and the query
/// rows only when the query has.
#[derive(Debug, Default)]
pub struct Catalog {
    answers: Vec<Answer>,
    entries: Vec<Entry>,
    files_generation: u64,
    built: bool,
    /// What the entries were filtered with.
    can: Can,
    query: Option<(String, View)>,
    rows: Rows,
}

impl Catalog {
    /// Tells the catalog the files changed, so the plugins reading them
    /// are asked again.
    pub fn files_changed(&mut self) {
        self.files_generation += 1;
    }

    /// The catalog for `view` and `files`, asking again only the plugins
    /// whose part of it changed. Rows the machine cannot carry out are left
    /// out (see [`Can`]).
    pub fn entries(
        &mut self,
        plugins: &Plugins,
        view: &View,
        files: &[File],
        can: Can,
    ) -> &[Entry] {
        self.answers.resize_with(plugins.len(), Answer::default);
        let stale: Vec<(usize, View, Option<u64>)> = plugins
            .iter()
            .enumerate()
            .filter(|(_, p)| p.has(Hook::Entries))
            .filter_map(|(i, p)| {
                let seen = p.view(view);
                let files = p.reads(Input::Files).then_some(self.files_generation);
                let answer = &self.answers[i];
                (answer.view.as_ref() != Some(&seen) || answer.files != files)
                    .then_some((i, seen, files))
            })
            .collect();
        if stale.is_empty() && self.built && self.can == can {
            return &self.entries;
        }
        let fresh = plugins.each(
            |i, _| stale.iter().any(|(s, ..)| *s == i),
            |p| {
                let mut seen = p.view(view);
                if p.reads(Input::Files) {
                    seen.files = files.to_vec();
                }
                plugins.entries(p, &seen)
            },
        );
        for ((index, rows), (_, seen, files)) in fresh.into_iter().zip(stale) {
            self.answers[index] = Answer {
                view: Some(seen),
                files,
                rows: rows.into_iter().filter_map(Entry::from_plugin).collect(),
            };
        }
        self.built = true;
        self.can = can;
        let mut entries: Vec<Entry> = self
            .answers
            .iter()
            .flat_map(|a| a.rows.iter())
            .filter(|e| e.possible(can))
            .cloned()
            .collect();
        // Stable: within a category, plugins' own order stands.
        entries.sort_by_key(|e| catalog_order(e.category));
        self.entries = entries;
        &self.entries
    }

    /// The rows for `query`, asked again only when it or the view changed.
    /// Only a query with no scope prefix has any, apart from a files query
    /// (`/` or `~`), which has the file rows of the plugins reading what
    /// the file index found.
    pub fn rows(&mut self, plugins: &Plugins, view: &View, query: &str) -> &Rows {
        let (scope, text) = scope(query);
        let files = scope == Scope::Files;
        if !(scope == Scope::All || files) || text.is_empty() {
            self.query = None;
            self.rows = Rows::default();
            return &self.rows;
        }
        if self
            .query
            .as_ref()
            .is_some_and(|(q, v)| q == query && v == view)
        {
            return &self.rows;
        }
        let answers = plugins.each(
            |_, p| p.has(Hook::Query) && (!files || p.reads(Input::Contents)),
            |p| plugins.query(p, view, text),
        );
        let mut rows = Rows::default();
        for row in answers.into_iter().flat_map(|(_, rows)| rows) {
            let position = row.position;
            let Some(entry) = Entry::from_plugin(row) else {
                continue;
            };
            if files && entry.category != Category::File {
                continue;
            }
            if entry.category == Category::Ask {
                rows.ask.get_or_insert(entry);
            } else if position == Position::Top {
                rows.top.push(entry);
            } else {
                rows.bottom.push(entry);
            }
        }
        self.query = Some((query.to_owned(), view.clone()));
        self.rows = rows;
        &self.rows
    }
}
