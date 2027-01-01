//! What the palette lists for the typed text.

use super::Prompt;
use crate::{
    palette::{self, Category, Entry},
    shell::Shell,
};

impl Prompt {
    /// Most of the catalog's rows listed at once, groups not opened.
    const LIMIT: usize = 60;

    /// The rows for the typed text, best first; none in the conversation.
    pub fn rows(&mut self, shell: &Shell) -> Vec<Entry> {
        if self.chat {
            return Vec::new();
        }
        let plugins = palette::plugins();
        let mut view = palette::view(shell, &self.apps);
        view.file_matches.clone_from(&self.file_matches);
        let mut rows = self.catalog.rows(plugins, &view, &self.query).clone();
        if let Some(model) = &shell.model {
            rows.offer_model(model);
        }
        let can = shell.can;
        let entries = self.catalog.entries(plugins, &view, &self.files, can);
        self.groups.set_windows(shell.apps_menus(&self.apps));
        let (query, history) = (&self.query, &self.history);
        let rows: Vec<Entry> = if let Some(inside) = &self.inside {
            let hits = self.groups.inside(&inside.group, entries, query, history);
            hits.into_iter().map(|hit| entries[hit].clone()).collect()
        } else {
            let hits = palette::search(entries, query, history);
            let folded = self.groups.fold(entries, &hits, query, history);
            let hits = Self::limit(entries, &folded.hits, Self::LIMIT);
            folded.show(entries, palette::list(entries, &hits, &rows, query))
        };
        self.selected = self.selected.min(rows.len().saturating_sub(1));
        rows
    }

    /// Which of the rows Enter runs.
    #[must_use]
    pub fn selected(&self) -> usize {
        self.selected
    }

    /// The text to ask the file index about: the typed text while the
    /// palette is open on a search the files plugin is asked for (no
    /// prefix, or `/` or `~`), and `None` otherwise.
    #[must_use]
    pub fn file_search(&self) -> Option<&str> {
        self.search(|scope| matches!(scope, palette::Scope::All | palette::Scope::Files))
    }

    /// The text to search the LosOS boxes for: the typed text while the
    /// palette is open on a search with no prefix, which is the only one
    /// the `boxes` plugin's rows show in, and `None` otherwise.
    #[must_use]
    pub fn box_search(&self) -> Option<&str> {
        self.search(|scope| matches!(scope, palette::Scope::All))
    }

    fn search(&self, asked: impl Fn(&palette::Scope) -> bool) -> Option<&str> {
        let (scope, text) = palette::scope(&self.query);
        let everywhere = self.open && !self.chat && self.inside.is_none();
        (everywhere && asked(&scope) && !text.is_empty()).then_some(text)
    }

    /// The first `limit` hits, with a share for every category that has any.
    fn limit(entries: &[Entry], hits: &[usize], limit: usize) -> Vec<usize> {
        if hits.len() <= limit {
            return hits.to_vec();
        }

        let mut categories: Vec<(Category, Vec<usize>)> = Vec::new();
        for &hit in hits {
            let category = entries[hit].category;
            if let Some((_, category_hits)) = categories
                .iter_mut()
                .find(|(existing, _)| *existing == category)
            {
                category_hits.push(hit);
            } else {
                categories.push((category, vec![hit]));
            }
        }

        let base_quota = limit / categories.len();
        let extra_quota = limit % categories.len();
        let mut included = vec![false; entries.len()];
        let mut included_count = 0;
        for (index, (_, category_hits)) in categories.iter().enumerate() {
            let quota = base_quota + usize::from(index < extra_quota);
            for &hit in category_hits.iter().take(quota) {
                included[hit] = true;
                included_count += 1;
            }
        }
        for &hit in hits {
            if included_count == limit {
                break;
            }
            if !included[hit] {
                included[hit] = true;
                included_count += 1;
            }
        }

        categories
            .into_iter()
            .flat_map(|(_, category_hits)| category_hits.into_iter().filter(|&hit| included[hit]))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_list_keeps_each_matching_category() {
        let mut entries: Vec<_> = (0..61)
            .map(|n| Entry::new(Category::App, "", format!("App {n}"), vec![]))
            .collect();
        entries.push(Entry::new(Category::Window, "", "Window", vec![]));
        entries.push(Entry::new(Category::Command, "", "Command", vec![]));

        let hits: Vec<_> = (0..entries.len()).collect();
        let limited = Prompt::limit(&entries, &hits, 60);

        assert_eq!(limited.len(), 60);
        for category in [Category::App, Category::Window, Category::Command] {
            assert!(
                limited.iter().any(|&hit| entries[hit].category == category),
                "{category:?} results should remain available"
            );
        }
    }
}
