//! An app's description as its page shows it: how it starts, and the rest.

use super::{Block, Component};

impl Block {
    /// How many of `blocks` are shown before the rest is asked for: the
    /// first paragraph, or the whole list of one that starts with a list.
    #[must_use]
    pub fn opening(blocks: &[Self]) -> usize {
        let items = blocks.iter().take_while(|block| block.is_item()).count();
        items.max(1).min(blocks.len())
    }

    const fn is_item(&self) -> bool {
        matches!(self, Self::Item(_))
    }
}

impl Component {
    /// Its description, without a first paragraph that only says its
    /// summary again.
    #[must_use]
    pub fn about(&self) -> &[Block] {
        match self.description.split_first() {
            Some((first, rest)) if Self::same(first.text(), &self.summary) => rest,
            _ => &self.description,
        }
    }

    /// Whether two lines say the same but for their case and full stop.
    fn same(one: &str, other: &str) -> bool {
        let plain = |line: &str| line.trim().trim_end_matches('.').to_lowercase();
        plain(one) == plain(other)
    }
}
