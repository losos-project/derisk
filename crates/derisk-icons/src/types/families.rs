//! Which types are kinds of others, as Markdown is a kind of text.

use std::collections::{HashMap, HashSet};

/// The types that types belong to, and the other names some go by.
#[derive(Debug, Default)]
pub(super) struct Families {
    parents: HashMap<String, Vec<String>>,
    names: HashMap<String, String>,
}

impl Families {
    /// Adds a line of `subclasses`: a type and the one it is a kind of.
    pub(super) fn add_parent(&mut self, line: &str) {
        if let Some((kind, parent)) = line.split_once(' ') {
            let parents = self.parents.entry(kind.to_owned()).or_default();
            parents.push(parent.to_owned());
        }
    }

    /// Adds a line of `aliases`: another name, and the type that has it.
    pub(super) fn add_name(&mut self, line: &str) {
        if let Some((other, kind)) = line.split_once(' ') {
            self.names.insert(other.to_owned(), kind.to_owned());
        }
    }

    fn named<'a>(&'a self, kind: &'a str) -> &'a str {
        self.names.get(kind).map_or(kind, String::as_str)
    }

    /// Whether the type `kind` is `wanted` or a kind of it. `wanted` may be
    /// all of a family, such as `image/*`.
    pub(super) fn is_a(&self, kind: &str, wanted: &str) -> bool {
        // Every file is a row of bytes.
        if matches!(wanted, "*/*" | "*" | "application/octet-stream") {
            return true;
        }
        let wanted = self.named(wanted);
        let family = wanted.strip_suffix('*');
        let fits = |kind: &str| {
            kind == wanted
                || family.is_some_and(|family| kind.starts_with(family))
                || (wanted == "text/plain" && kind.starts_with("text/"))
        };
        let mut left = vec![self.named(kind)];
        let mut seen = HashSet::new();
        while let Some(kind) = left.pop() {
            if fits(kind) {
                return true;
            }
            if seen.insert(kind) {
                let parents = self.parents.get(kind).into_iter().flatten();
                left.extend(parents.map(|parent| self.named(parent)));
            }
        }
        false
    }
}
