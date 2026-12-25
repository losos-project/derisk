//! Data that other programs registered for the palette's plugins.

use std::collections::BTreeMap;

/// Most programs that may register palette data at once.
const MAX_SOURCES: usize = 32;

/// Largest registration, as JSON text: a browser's tabs and extensions fit
/// many times over.
const MAX_SOURCE_BYTES: usize = 256 << 10;

/// Data programs registered for the palette's plugins over the agent socket
/// (`register_palette`), such as a browser's tabs, and which connection, if
/// any, owns each. Plugins that asked for a source see its data; picks from
/// their rows go back to the owner as `palette` events ([`event`]).
#[derive(Clone, Debug, Default)]
pub struct Sources {
    data: BTreeMap<String, serde_json::Value>,
    owners: BTreeMap<String, u64>,
}

impl Sources {
    /// Registers `source`'s data for `owner` (none for a headless agent).
    ///
    /// # Errors
    /// Another connection owns it, its name is not allowed, its data is too
    /// big or there are too many.
    pub fn register(
        &mut self,
        source: String,
        data: serde_json::Value,
        owner: Option<u64>,
    ) -> Result<(), String> {
        let valid = (1..=32).contains(&source.len())
            && source
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
        if !valid {
            return Err(format!(
                "palette source {source:?} must be 1-32 characters of a-z, 0-9 and -"
            ));
        }
        // One program cannot speak for another.
        if let Some(&other) = self.owners.get(&source)
            && Some(other) != owner
        {
            return Err(format!(
                "another connection registered palette source {source}"
            ));
        }
        let size = data.to_string().len();
        if size > MAX_SOURCE_BYTES {
            return Err(format!(
                "palette data for {source} is {size} bytes, more than {MAX_SOURCE_BYTES}"
            ));
        }
        if !self.data.contains_key(&source) && self.data.len() >= MAX_SOURCES {
            return Err(format!(
                "at most {MAX_SOURCES} programs may register palette data"
            ));
        }
        match owner {
            Some(owner) => self.owners.insert(source.clone(), owner),
            None => self.owners.remove(&source),
        };
        self.data.insert(source, data);
        Ok(())
    }

    /// Removes `source`, which `owner` registered.
    ///
    /// # Errors
    /// Another connection owns it, or there is no such source.
    pub fn remove(&mut self, source: &str, owner: Option<u64>) -> Result<(), String> {
        if let Some(&other) = self.owners.get(source)
            && Some(other) != owner
        {
            return Err(format!(
                "another connection registered palette source {source}"
            ));
        }
        self.owners.remove(source);
        self.data
            .remove(source)
            .map(drop)
            .ok_or_else(|| format!("no palette source {source}"))
    }

    /// Removes what connection `owner` registered, as it closes.
    pub fn disown(&mut self, owner: u64) {
        let gone: Vec<String> = self
            .owners
            .iter()
            .filter(|&(_, &o)| o == owner)
            .map(|(s, _)| s.clone())
            .collect();
        for source in gone {
            self.owners.remove(&source);
            self.data.remove(&source);
        }
    }

    /// Whether `source` is registered.
    #[must_use]
    pub fn has(&self, source: &str) -> bool {
        self.data.contains_key(source)
    }

    /// The connection to tell of a pick from `source`'s rows.
    #[must_use]
    pub fn recipient(&self, source: &str) -> Option<u64> {
        self.owners.get(source).copied()
    }

    /// Every registration, by source.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &serde_json::Value)> {
        self.data.iter().map(|(s, d)| (s.as_str(), d))
    }
}

/// The event a source's owner hears when a row of its is picked:
/// `{"event":"palette","source":"danube","command":{...}}`.
#[must_use]
pub fn event(source: &str, command: &serde_json::Value) -> serde_json::Value {
    serde_json::json!({"event": "palette", "source": source, "command": command})
}
