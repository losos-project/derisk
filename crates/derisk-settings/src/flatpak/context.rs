//! The `[Context]` group of a flatpak keyfile: static permissions, granted
//! and taken away.

use std::collections::BTreeMap;

/// A `[Context]` key of a flatpak keyfile.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, PartialOrd, Ord)]
pub enum Key {
    /// `shared=`: network, ipc.
    Shared,
    /// `sockets=`: wayland, x11, pulseaudio, cups, ...
    Sockets,
    /// `devices=`: dri, all, kvm, ...
    Devices,
    /// `features=`: bluetooth, devel, ...
    Features,
    /// `filesystems=`: home, host, xdg-download, paths.
    Filesystems,
}

impl Key {
    /// Every key, in file order.
    pub const ALL: [Self; 5] = [
        Self::Shared,
        Self::Sockets,
        Self::Devices,
        Self::Features,
        Self::Filesystems,
    ];

    /// The key's name in the keyfile.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Shared => "shared",
            Self::Sockets => "sockets",
            Self::Devices => "devices",
            Self::Features => "features",
            Self::Filesystems => "filesystems",
        }
    }
}

/// The `[Context]` group: per key, each value and whether it is granted
/// (`x`, or `x:ro`/`x:rw`/`x:create` for filesystems) or taken away (`!x`).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Context {
    entries: BTreeMap<(Key, String), Grant>,
}

/// How a permission is set.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Grant {
    /// Granted (read-write for filesystems).
    Yes,
    /// Read-only (filesystems only).
    ReadOnly,
    /// Taken away.
    No,
}

impl Context {
    /// Parses the `[Context]` group of a flatpak keyfile.
    pub fn parse(keyfile: &str) -> Self {
        let mut context = Self::default();
        let mut in_context = false;
        for line in keyfile.lines().map(str::trim) {
            if line.starts_with('[') {
                in_context = line == "[Context]";
                continue;
            }
            if !in_context || line.starts_with('#') {
                continue;
            }
            let Some((name, values)) = line.split_once('=') else {
                continue;
            };
            let Some(key) = Key::ALL.into_iter().find(|k| k.name() == name.trim()) else {
                continue;
            };
            for value in values.split(';').map(str::trim).filter(|v| !v.is_empty()) {
                let (value, grant) = match value.strip_prefix('!') {
                    Some(v) => (v, Grant::No),
                    None => match value.strip_suffix(":ro") {
                        Some(v) => (v, Grant::ReadOnly),
                        None => (
                            value
                                .strip_suffix(":rw")
                                .or_else(|| value.strip_suffix(":create"))
                                .unwrap_or(value),
                            Grant::Yes,
                        ),
                    },
                };
                context.entries.insert((key, value.to_owned()), grant);
            }
        }
        context
    }

    /// How `value` under `key` is set here, if at all.
    #[must_use]
    pub fn get(&self, key: Key, value: &str) -> Option<Grant> {
        self.entries.get(&(key, value.to_owned())).copied()
    }

    /// Sets or clears `value` under `key`.
    pub fn set(&mut self, key: Key, value: &str, grant: Option<Grant>) {
        match grant {
            Some(g) => {
                self.entries.insert((key, value.to_owned()), g);
            }
            None => {
                self.entries.remove(&(key, value.to_owned()));
            }
        }
    }

    /// Every value set under `key`.
    pub fn values(&self, key: Key) -> impl Iterator<Item = (&str, Grant)> {
        self.entries
            .iter()
            .filter(move |((k, _), _)| *k == key)
            .map(|((_, v), g)| (v.as_str(), *g))
    }

    /// `self` with `over` applied on top, as flatpak merges overrides.
    #[must_use]
    pub fn merged(&self, over: &Self) -> Self {
        let mut merged = self.clone();
        merged.entries.extend(over.entries.clone());
        merged
    }

    /// Whether nothing is set.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Replaces the `[Context]` group in `keyfile`, keeping every other
    /// group (session bus policy, environment) as it was.
    #[must_use]
    pub fn write_into(&self, keyfile: &str) -> String {
        let mut out = String::new();
        let mut skipping = false;
        for line in keyfile.lines() {
            if line.trim().starts_with('[') {
                skipping = line.trim() == "[Context]";
            }
            if !skipping {
                out.push_str(line);
                out.push('\n');
            }
        }
        if !self.is_empty() {
            if !out.is_empty() && !out.ends_with("\n\n") {
                out.push('\n');
            }
            out.push_str("[Context]\n");
            for key in Key::ALL {
                let values: Vec<String> = self
                    .values(key)
                    .map(|(v, g)| match g {
                        Grant::Yes => v.to_owned(),
                        Grant::ReadOnly => format!("{v}:ro"),
                        Grant::No => format!("!{v}"),
                    })
                    .collect();
                if !values.is_empty() {
                    out.push_str(&format!("{}={};\n", key.name(), values.join(";")));
                }
            }
        }
        out.trim_start_matches('\n').to_owned()
    }
}
