//! Words that are on the screen more than once.

use std::collections::BTreeMap;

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
            for word in line.split(|letter: char| !letter.is_alphanumeric() && letter != '\'') {
                if let Some(word) = Self::plain(word) {
                    words.0.entry(word).or_default().push(line.clone());
                }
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
    /// same word. Nothing for a number, a letter, and a word that only joins
    /// others.
    fn plain(word: &str) -> Option<String> {
        let word = word.trim_matches('\'').to_lowercase();
        let letters = word.chars().filter(|letter| letter.is_alphabetic());
        if letters.count() < 2 || Self::joins(&word) {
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

    fn joins(word: &str) -> bool {
        matches!(
            word,
            "a" | "an"
                | "the"
                | "this"
                | "that"
                | "these"
                | "those"
                | "it"
                | "its"
                | "they"
                | "them"
                | "their"
                | "you"
                | "your"
                | "one"
                | "some"
                | "any"
                | "all"
                | "each"
                | "every"
                | "no"
                | "not"
                | "none"
                | "nothing"
                | "only"
                | "and"
                | "or"
                | "but"
                | "so"
                | "if"
                | "than"
                | "then"
                | "when"
                | "while"
                | "until"
                | "as"
                | "how"
                | "what"
                | "which"
                | "who"
                | "where"
                | "why"
                | "there"
                | "here"
                | "of"
                | "to"
                | "in"
                | "on"
                | "at"
                | "by"
                | "for"
                | "from"
                | "with"
                | "without"
                | "into"
                | "out"
                | "off"
                | "up"
                | "down"
                | "over"
                | "under"
                | "after"
                | "before"
                | "is"
                | "are"
                | "was"
                | "be"
                | "been"
                | "has"
                | "have"
                | "had"
                | "do"
                | "does"
                | "did"
                | "can"
                | "can't"
                | "cannot"
                | "could"
                | "will"
                | "would"
                | "may"
                | "should"
                | "must"
                | "isn't"
                | "aren't"
                | "don't"
                | "doesn't"
                | "more"
                | "less"
                | "other"
                | "another"
                | "too"
                | "also"
                | "now"
                | "yet"
                | "again"
                | "just"
                | "between"
        )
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

#[cfg(test)]
mod tests;
