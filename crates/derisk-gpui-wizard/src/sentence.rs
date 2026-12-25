//! What has been chosen, as one sentence with a gap for each page.

use std::ops::Range;

use derisk_nearest::Nearest;
use derisk_scene::Brand;
use gpui::{HighlightStyle, StyledText};

use super::stage::Painter;

/// One gap of a [`Sentence`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Gap {
    /// Filled in.
    Said,
    /// Being asked for.
    Asked,
    /// Not reached yet, so only its size shows.
    Later,
    /// Filled in, and nobody's business.
    Secret,
}

/// The sentence, built from its start.
#[derive(Clone, Debug, Default)]
pub struct Sentence {
    text: String,
    gaps: Vec<(Range<usize>, Gap)>,
    page: usize,
    /// How much of it is blacked out from the start, 0 to 1.
    covered: f32,
}

impl Sentence {
    /// A sentence read on `page`, `covered` of it blacked out.
    #[must_use]
    pub fn new(page: usize, covered: f32) -> Self {
        Self {
            page,
            covered,
            ..Self::default()
        }
    }

    /// Words between the gaps.
    #[must_use]
    pub fn say(mut self, words: &str) -> Self {
        self.text += words;
        self
    }

    /// The gap `page` fills with `words`.
    #[must_use]
    pub fn gap(self, page: usize, words: &str) -> Self {
        let gap = match page.cmp(&self.page) {
            std::cmp::Ordering::Less => Gap::Said,
            std::cmp::Ordering::Equal => Gap::Asked,
            std::cmp::Ordering::Greater => Gap::Later,
        };
        self.push(gap, words)
    }

    /// The same for something that is never shown.
    #[must_use]
    pub fn secret(self, page: usize, words: &str) -> Self {
        let gap = if page > self.page {
            Gap::Later
        } else {
            Gap::Secret
        };
        self.push(gap, words)
    }

    fn push(mut self, gap: Gap, words: &str) -> Self {
        let start = self.text.len();
        self.text += words;
        self.gaps.push((start..self.text.len(), gap));
        self
    }

    /// Where the black ends, on the edge of a letter.
    fn black(&self) -> usize {
        let letters: f32 = self.text.chars().count().nearest();
        let covered = (letters * self.covered.clamp(0.0, 1.0)).round().nearest();
        let mut ends = self.text.char_indices().map(|(at, _)| at);
        ends.nth(covered).unwrap_or(self.text.len())
    }

    /// The sentence, to draw in dark words on water.
    #[must_use]
    pub fn element(self) -> StyledText {
        let night = Painter::colour(Brand::Ground.colour());
        let light = Painter::colour(Brand::Ink.colour());
        let marked = |words, behind| HighlightStyle {
            color: Some(words),
            background_color: Some(behind),
            ..HighlightStyle::default()
        };
        // As dark as its own words, so only how long they are shows.
        let redacted = Painter::colour(Brand::Accent.to(Brand::Ground, 0.17));
        let black = self.black();
        let mut highlights = Vec::new();
        if black > 0 {
            highlights.push((0..black, marked(night, night)));
        }
        for (range, gap) in &self.gaps {
            let range = range.start.max(black)..range.end;
            if range.is_empty() {
                continue;
            }
            highlights.push((
                range,
                match gap {
                    Gap::Said => marked(night, light.opacity(0.34)),
                    Gap::Asked => marked(night, light),
                    Gap::Later => marked(redacted, redacted),
                    Gap::Secret => marked(night, night),
                },
            ));
        }
        StyledText::new(self.text).with_highlights(highlights)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gaps_show_up_to_the_page_and_the_black_ends_between_letters() {
        let sentence = Sentence::new(1, 0.5)
            .say("I read ")
            .gap(0, "slovenčinu")
            .say(", type in ")
            .gap(1, "Slovak")
            .secret(2, "hush");
        let gaps: Vec<Gap> = sentence.gaps.iter().map(|(_, gap)| *gap).collect();
        assert_eq!(gaps, [Gap::Said, Gap::Asked, Gap::Later]);
        assert!(sentence.text.is_char_boundary(sentence.black()));
        assert_eq!(Sentence::new(1, 1.0).say("ab").black(), 2);
    }
}
