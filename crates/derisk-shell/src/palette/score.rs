//! How well an entry matches the typed text.

use derisk_nearest::Nearest;

use super::entry::Entry;

/// Scores how well `query` matches `text`, ignoring case; `None` if some
/// query character is missing.
///
/// Contiguous matches beat scattered ones, and matches at the start of the
/// text or of a word beat matches inside a word.
#[must_use]
pub fn fuzzy(text: &str, query: &str) -> Option<u32> {
    let text: Vec<char> = text.to_lowercase().chars().collect();
    let query: Vec<char> = query.to_lowercase().chars().collect();
    if query.is_empty() {
        return Some(0);
    }
    let typed: u32 = query.len().nearest();
    let word_start = |i: usize| i == 0 || !text[i - 1].is_alphanumeric();
    // A contiguous substring, best at a word start.
    let substring = (0..text.len())
        .filter(|&i| text[i..].starts_with(&query))
        .map(|i| {
            let mut score = 100 + 10 * typed;
            if i == 0 {
                score += 60;
            } else if word_start(i) {
                score += 40;
            }
            score.saturating_sub(i.nearest())
        })
        .max();
    if substring.is_some() {
        return substring;
    }
    // Otherwise every character in order, rewarding runs and word starts.
    let mut score = 0u32;
    let mut at = 0usize;
    let mut previous: Option<usize> = None;
    for &c in &query {
        let i = (at..text.len()).find(|&i| text[i] == c)?;
        score += 4;
        if previous == Some(i.wrapping_sub(1)) {
            score += 8;
        }
        if word_start(i) {
            score += 10;
        }
        previous = Some(i);
        at = i + 1;
    }
    Some(score)
}

/// Scores an entry for a (possibly multi-word) query; every word must match
/// the title, detail or keywords. Title matches count double.
pub(super) fn score(entry: &Entry, query: &str) -> Option<u32> {
    query.split_whitespace().try_fold(0u32, |total, word| {
        let title = fuzzy(&entry.title, word).map(|s| s * 2);
        let detail = fuzzy(&entry.detail, word);
        let keywords = entry
            .keywords
            .split_whitespace()
            .filter_map(|k| fuzzy(k, word))
            .max();
        [title, detail, keywords]
            .into_iter()
            .flatten()
            .max()
            .map(|s| total + s)
    })
}

/// Whether every word of `query` is somewhere in the entry as it was typed,
/// rather than its letters scattered over a word.
pub(super) fn has(entry: &Entry, query: &str) -> bool {
    let texts = [&entry.title, &entry.detail, &entry.keywords].map(|text| text.to_lowercase());
    let query = query.to_lowercase();
    query
        .split_whitespace()
        .all(|word| texts.iter().any(|text| text.contains(word)))
}
