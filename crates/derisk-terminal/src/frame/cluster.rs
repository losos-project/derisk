//! What a row's cells are drawn as: one letter with its marks at a time,
//! which in the scripts of India may be several cells, and in Arabic joined
//! to its neighbours.

use alacritty_terminal::term::cell::Flags;
use swash::text::{Codepoint as _, JoiningType};
use unicode_segmentation::UnicodeSegmentation as _;

use super::row::Item;
use crate::font::Fonts;

/// Cells drawn as one.
pub(super) struct Cluster<'a> {
    cells: &'a [Item],
    text: String,
}

impl<'a> Cluster<'a> {
    /// The clusters of `row`, in the order they are read.
    pub(super) fn of(row: &'a [Item]) -> Vec<Self> {
        let mut clusters = Vec::new();
        let mut rest = row;
        while !rest.is_empty() {
            let (cluster, left) = Self::first(rest);
            clusters.push(cluster);
            rest = left;
        }
        Self::join(&mut clusters);
        clusters
    }

    /// Its cells.
    pub(super) const fn cells(&self) -> &'a [Item] {
        self.cells
    }

    /// Its text, to draw.
    pub(super) fn into_text(self) -> String {
        self.text
    }

    /// The cluster `row` starts with, and the cells after it.
    fn first(row: &'a [Item]) -> (Self, &'a [Item]) {
        let mut text: String = row[0].chars().collect();
        let mut end = 1;
        while let Some(next) = row.get(end) {
            if !next.flags.contains(Flags::WIDE_CHAR_SPACER) {
                let length = text.len();
                // Nothing before the combining marks adds to a letter.
                if next.c < '\u{300}' || !row[0].is_styled_as(next) {
                    break;
                }
                text.extend(next.chars());
                if text.graphemes(true).nth(1).is_some() {
                    text.truncate(length);
                    break;
                }
            }
            end += 1;
        }
        let (cells, left) = row.split_at(end);
        (Self { cells, text }, left)
    }

    /// Marks the letters that join the one beside them, since each is drawn
    /// by itself.
    fn join(clusters: &mut [Self]) {
        for at in 1..clusters.len() {
            let (before, after) = clusters.split_at_mut(at);
            let (left, right) = (&mut before[at - 1].text, &mut after[0].text);
            let onward = left.chars().rev().map(char::joining_type);
            let back = right.chars().map(char::joining_type);
            if Self::joins(onward, JoiningType::L) && Self::joins(back, JoiningType::R) {
                left.push(Fonts::joiner());
                right.insert(0, Fonts::joiner());
            }
        }
    }

    /// Whether the letter `types` start with, past its marks, joins another
    /// on the side `towards`.
    fn joins(mut types: impl Iterator<Item = JoiningType>, towards: JoiningType) -> bool {
        types
            .find(|&kind| kind != JoiningType::T)
            .is_some_and(|kind| {
                kind == towards
                    || kind == JoiningType::D
                    || (towards == JoiningType::R
                        && matches!(kind, JoiningType::Alaph | JoiningType::DalathRish))
            })
    }
}

#[cfg(test)]
mod tests;
