//! The keyboard layouts on offer, out of xkeyboard-config's own registry.

mod keys;
#[cfg(test)]
mod tests;
mod usual;

use std::fs;

use derisk_install::locale::Group;
use roxmltree::{Document, Node, ParsingOptions};
use xkbcommon::xkb::{CONTEXT_NO_FLAGS, Context};

pub use usual::Usual;

/// A keyboard layout, or one variant of it.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Layout {
    /// The XKB name, such as `sk`.
    pub name: String,
    /// The XKB variant, such as `qwerty`; empty for the layout itself.
    pub variant: String,
    /// What xkeyboard-config calls it, such as `Slovak (QWERTY)`.
    pub description: String,
    /// The languages it is for, as ISO 639 writes them: `slk`.
    pub languages: Vec<String>,
    /// The countries it is for, as ISO 3166 writes them: `SK`.
    pub countries: Vec<String>,
}

impl Layout {
    /// The layouts installed, from the registry (`rules/base.xml`) beside the
    /// symbols xkbcommon compiles; it knows where the system keeps them.
    #[must_use]
    pub fn installed() -> Vec<Self> {
        Context::new(CONTEXT_NO_FLAGS)
            .include_paths()
            .find_map(|root| fs::read_to_string(root.join("rules/base.xml")).ok())
            .map(|registry| Self::list(&registry))
            .unwrap_or_default()
    }

    /// The layouts and variants in `registry`, sorted by description.
    #[must_use]
    pub fn list(registry: &str) -> Vec<Self> {
        let options = ParsingOptions {
            allow_dtd: true,
            ..ParsingOptions::default()
        };
        let Ok(document) = Document::parse_with_options(registry, options) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for node in document.descendants().filter(|n| n.has_tag_name("layout")) {
            let layout = Self::read(node);
            out.extend(
                node.descendants()
                    .filter(|n| n.has_tag_name("variant"))
                    .map(|n| Self::read(n).variant_of(&layout)),
            );
            out.push(layout);
        }
        out.sort_by(|a, b| a.description.cmp(&b.description));
        out
    }

    /// What the `configItem` of a layout or a variant says.
    fn read(node: Node) -> Self {
        let item = node.children().find(|n| n.has_tag_name("configItem"));
        let texts = |tag: &str| -> Vec<String> {
            item.iter()
                .flat_map(Node::descendants)
                .filter(|n| n.has_tag_name(tag))
                .filter_map(|n| n.text())
                .map(|text| text.trim().to_owned())
                .collect()
        };
        let first = |tag| texts(tag).into_iter().next().unwrap_or_default();
        Self {
            name: first("name"),
            variant: String::new(),
            description: first("description"),
            languages: texts("iso639Id"),
            countries: texts("iso3166Id"),
        }
    }

    /// This as a variant of `layout`, whose languages and countries it has
    /// unless it names its own.
    fn variant_of(self, layout: &Self) -> Self {
        let or = |own: Vec<String>, theirs: &[String]| {
            if own.is_empty() { theirs.to_vec() } else { own }
        };
        Self {
            name: layout.name.clone(),
            variant: self.name,
            description: self.description,
            languages: or(self.languages, &layout.languages),
            countries: or(self.countries, &layout.countries),
        }
    }

    /// Its XKB names, as a keyboard has them.
    #[must_use]
    pub fn group(&self) -> Group {
        (self.name.clone(), self.variant.clone())
    }

    /// Its XKB names in one: `sk`, or `sk qwerty`.
    #[must_use]
    pub fn code(&self) -> String {
        format!("{} {}", self.name, self.variant).trim_end().into()
    }
}
