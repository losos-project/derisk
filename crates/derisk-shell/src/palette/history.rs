//! What was picked before.

use std::collections::BTreeMap;

use super::entry::Entry;

/// How often each entry was chosen, so frequent picks rank first.
#[derive(Clone, Debug, Default)]
pub struct History {
    uses: BTreeMap<String, u32>,
    clock: u32,
    last: BTreeMap<String, u32>,
}

impl History {
    /// Remembers that `entry` was chosen.
    pub fn record(&mut self, entry: &Entry) {
        let key = entry.key();
        self.clock += 1;
        *self.uses.entry(key.clone()).or_default() += 1;
        self.last.insert(key, self.clock);
    }

    /// Ranking boost for an entry: grows with use and recency.
    #[must_use]
    pub fn boost(&self, entry: &Entry) -> u32 {
        let key = entry.key();
        let uses = self.uses.get(&key).copied().unwrap_or(0).min(10);
        let recency = self
            .last
            .get(&key)
            .map_or(0, |&t| 20u32.saturating_sub(self.clock - t));
        uses * 20 + recency * 3
    }
}
