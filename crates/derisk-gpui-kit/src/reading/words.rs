//! Words that are on the screen more than once.

use std::collections::BTreeMap;

use small::Small;

/// The words on a screen, each with the texts it is in.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Words(BTreeMap<String, Vec<String>>);

impl Words {
    /// The words of `lines`. A whole sentence has none: it has to name what
    /// it is about, which a label beside it may as well.
    #[must_use]
    pub fn of(lines: impl IntoIterator<Item = String>) -> Self {
        let mut words = Self::default();
        for line in lines.into_iter().filter(|line| !Self::is_sentence(line)) {
            for word in Self::read(&line) {
                words.0.entry(word).or_default().push(line.clone());
            }
        }
        words
    }

    /// The words that are there twice or more, but for `content`: what the
    /// person or another program named.
    #[must_use]
    pub fn twice(mut self, content: &[&str]) -> Self {
        let content: Vec<_> = content
            .iter()
            .filter_map(|word| Self::plain(word))
            .collect();
        self.0
            .retain(|word, texts| texts.len() > 1 && !content.contains(word));
        self
    }

    /// The words of `line`, but for addresses, names out of code and the units
    /// of numbers.
    fn read(line: &str) -> Vec<String> {
        let apart = |letter: char| !letter.is_alphanumeric() && letter != '\'';
        let named =
            |part: &str| part.contains("://") || part.contains('_') || part.starts_with('/');
        let parts = line.split_whitespace().filter(|part| !named(part));
        let words = parts.flat_map(|part| part.split(apart));
        words.filter_map(Self::plain).collect()
    }

    /// Whether `line` is a sentence and not a label, a value or a heading.
    fn is_sentence(line: &str) -> bool {
        line.trim_end().ends_with('.') && line.split_whitespace().count() > 3
    }

    /// Whether there is none.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// `word` as it is compared: one of several things and the several are the
    /// same word. Nothing for a number, a unit, a letter, and a word that
    /// only joins others.
    fn plain(word: &str) -> Option<String> {
        let word = word.trim_matches('\'').to_lowercase();
        let letters = word.chars().filter(|letter| letter.is_alphabetic());
        if letters.count() < 2 || Small::joins(&word) || Small::is_unit(&word) {
            return None;
        }
        Some(Self::one_of(&word).unwrap_or(word))
    }

    /// The word for one of the several that `word` is for.
    fn one_of(word: &str) -> Option<String> {
        if let Some(one) = word.strip_suffix("ies") {
            return Some(format!("{one}y"));
        }
        let ends = ["ss", "x", "sh", "tch"];
        let one = word.strip_suffix("es");
        let one = one.filter(|one| ends.iter().any(|end| one.ends_with(end)));
        let one = one.or_else(|| {
            let one = word.strip_suffix('s')?;
            (one.chars().count() > 2 && !one.ends_with(['s', 'u', 'i'])).then_some(one)
        })?;
        Some(one.to_owned())
    }
}

impl std::fmt::Display for Words {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (word, texts) in &self.0 {
            writeln!(f, "  {word}: {texts:?}")?;
        }
        Ok(())
    }
}

mod small;
#[cfg(test)]
mod tests;
