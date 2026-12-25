//! Word prediction: completions, corrections of one typo, and likely next
//! words.

use std::collections::HashMap;

mod store;
mod words;
use words::WORDS;

/// Scores words and word pairs for completion.
#[derive(Clone, Debug, Default)]
pub struct Predictor {
    /// Built-in rank weight plus what was learned.
    words: HashMap<String, u32>,
    /// How often each word followed another.
    pairs: HashMap<(String, String), u32>,
    learned: HashMap<String, u32>,
    dirty: bool,
}

/// How much one use of a word counts against the built-in list's weights.
const LEARNED_WEIGHT: u32 = 400;

impl Predictor {
    /// A predictor that knows the built-in word list.
    #[must_use]
    pub fn with_builtin_words() -> Self {
        let mut p = Self::default();
        let words: Vec<&str> = WORDS.split_whitespace().collect();
        // Earlier words are more common: 1 for the last, one more for each
        // before it, and a word listed twice counts where it stands first.
        for (weight, word) in (1..).zip(words.into_iter().rev()) {
            p.words.insert(word.to_owned(), weight);
        }
        p
    }

    /// Adds words the person is likely to type (app names, contacts), at
    /// `weight`, without counting them as learned.
    pub fn add_vocabulary<'a>(&mut self, words: impl IntoIterator<Item = &'a str>, weight: u32) {
        for word in words {
            let word = word.trim().to_lowercase();
            if word.chars().count() > 1 && word.chars().all(|c| c.is_alphanumeric() || c == '\'') {
                let w = self.words.entry(word).or_insert(0);
                *w = (*w).max(weight);
            }
        }
    }

    /// Records a typed word, and the word before it.
    pub fn learn(&mut self, word: &str, previous: Option<&str>) {
        let word = word.to_lowercase();
        if word.chars().count() < 2 || word.chars().count() > 32 {
            return;
        }
        *self.learned.entry(word.clone()).or_default() += 1;
        if let Some(previous) = previous {
            *self
                .pairs
                .entry((previous.to_lowercase(), word.clone()))
                .or_default() += 1;
        }
        self.words.entry(word).or_insert(0);
        self.dirty = true;
    }

    fn score(&self, word: &str, previous: Option<&str>) -> u64 {
        let base = u64::from(self.words.get(word).copied().unwrap_or(0));
        let learned = u64::from(self.learned.get(word).copied().unwrap_or(0));
        let pair = previous
            .and_then(|p| self.pairs.get(&(p.to_lowercase(), word.to_owned())))
            .copied()
            .map_or(0, u64::from);
        base + learned * u64::from(LEARNED_WEIGHT) + pair * u64::from(LEARNED_WEIGHT) * 4
    }

    /// Up to `n` suggestions for `prefix` after `previous`. With an empty
    /// prefix, the words that most often followed `previous`. Otherwise
    /// completions first, then corrections of one typo, keeping the case of
    /// the prefix's first letter.
    pub fn complete(&self, prefix: &str, previous: Option<&str>, n: usize) -> Vec<String> {
        let lower = prefix.to_lowercase();
        if lower.is_empty() {
            let Some(previous) = previous.map(str::to_lowercase) else {
                return Vec::new();
            };
            let mut next: Vec<(&String, u32)> = self
                .pairs
                .iter()
                .filter(|((p, _), _)| *p == previous)
                .map(|((_, w), c)| (w, *c))
                .collect();
            next.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
            return next.into_iter().take(n).map(|(w, _)| w.clone()).collect();
        }
        let rank = |words: Vec<&String>| {
            let mut scored: Vec<(u64, &String)> = words
                .into_iter()
                .map(|w| (self.score(w, previous), w))
                .collect();
            scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(b.1)));
            scored
                .into_iter()
                .map(|(_, w)| w.clone())
                .collect::<Vec<_>>()
        };
        let mut out = rank(
            self.words
                .keys()
                .filter(|w| w.starts_with(&lower) && **w != lower)
                .collect(),
        );
        out.truncate(n);
        if out.len() < n {
            let fixes = rank(
                self.words
                    .keys()
                    .filter(|w| **w != lower && !w.starts_with(&lower) && one_edit(w, &lower))
                    .collect(),
            );
            out.extend(fixes.into_iter().take(n - out.len()));
        }
        let capital = prefix.chars().next().is_some_and(char::is_uppercase);
        out.into_iter()
            .map(|w| if capital { capitalize(&w) } else { w })
            .collect()
    }

    /// Whether something was learned since the last [`Predictor::save`].
    #[must_use]
    pub fn is_dirty(&self) -> bool {
        self.dirty
    }
}

/// Whether `a` and `b` differ by one inserted, deleted, replaced or swapped
/// character.
fn one_edit(a: &str, b: &str) -> bool {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    if a.len().abs_diff(b.len()) > 1 || b.len() < 2 {
        return false;
    }
    let start = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let (ra, rb) = (&a[start..], &b[start..]);
    match ra.len().cmp(&rb.len()) {
        std::cmp::Ordering::Equal => {
            ra[1..] == rb[1..]
                || (ra.len() >= 2 && ra[0] == rb[1] && ra[1] == rb[0] && ra[2..] == rb[2..])
        }
        std::cmp::Ordering::Greater => ra[1..] == *rb,
        std::cmp::Ordering::Less => *ra == rb[1..],
    }
}

fn capitalize(word: &str) -> String {
    let mut chars = word.chars();
    chars
        .next()
        .map(|c| c.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::one_edit;

    #[test]
    fn one_edit_distance() {
        assert!(one_edit("the", "teh"));
        assert!(one_edit("hello", "helo"));
        assert!(one_edit("helo", "hello"));
        assert!(one_edit("cat", "cut"));
        assert!(!one_edit("cat", "dog"));
    }
}
