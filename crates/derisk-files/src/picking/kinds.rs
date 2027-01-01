//! Which files an app can use, by their names or by their types.

use std::{io::Read as _, rc::Rc};

use derisk_file_choice::{Filter, Rule};
use derisk_icons::FileTypes;
use derisk_sys::fs::File;
use glob::{MatchOptions, Pattern};

use crate::{Entry, Kind};

/// The files that one of an app's filters lets through.
#[derive(Clone, Debug)]
pub struct Kinds {
    names: Vec<Pattern>,
    types: Vec<String>,
    known: Rc<FileTypes>,
}

impl Kinds {
    /// Those of `filter`, by the types that `known` gives files.
    #[must_use]
    pub fn of(filter: &Filter, known: Rc<FileTypes>) -> Self {
        let mut kinds = Self {
            names: Vec::new(),
            types: Vec::new(),
            known,
        };
        for rule in &filter.rules {
            match rule {
                Rule::Type(name) => kinds.types.push(name.clone()),
                Rule::Name(text) => {
                    let pattern = Pattern::new(text);
                    let pattern = pattern.or_else(|_| Pattern::new(&Pattern::escape(text)));
                    kinds.names.extend(pattern);
                }
            }
        }
        kinds
    }

    /// Whether `entry` is listed: folders always are, to go through them.
    #[must_use]
    pub fn admit(&self, entry: &Entry) -> bool {
        // An app that asks for `*.png` means a camera's `IMG_1.PNG` too.
        let options = MatchOptions {
            case_sensitive: false,
            ..MatchOptions::new()
        };
        let mut names = self.names.iter();
        entry.kind == Kind::Directory
            || names.any(|name| name.matches_with(&entry.name, options))
            || (!self.types.is_empty() && self.has_type(entry))
    }

    fn has_type(&self, entry: &Entry) -> bool {
        let kind = self.known.of(&entry.name);
        let kind = kind.unwrap_or_else(|| Self::inside(entry));
        let mut wanted = self.types.iter();
        wanted.any(|wanted| self.known.is_a(kind, wanted))
    }

    /// The type of a file whose name tells none: text, or not.
    fn inside(entry: &Entry) -> &'static str {
        const ANY: &str = "application/octet-stream";
        if entry.kind != Kind::File {
            return ANY;
        }
        let mut start = [0; 512];
        let read = File::open(&entry.path).and_then(|mut file| file.read(&mut start));
        match read {
            Ok(length) if !start[..length].contains(&0) => "text/plain",
            _ => ANY,
        }
    }
}
