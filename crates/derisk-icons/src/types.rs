//! The icons for a file by its name, as the computer's shared MIME database
//! has them.

mod families;

use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

use derisk_sys::fs;
use glob::Pattern;

use crate::{FileKind, files::data_dirs};
use families::Families;

/// The types files have by their names, and the icons of those types, from
/// the [shared MIME database] apps and the computer add their types to.
///
/// [shared MIME database]: https://specifications.freedesktop.org/shared-mime-info-spec/latest/
#[derive(Debug, Default)]
pub struct FileTypes {
    /// By a whole name, such as `makefile`.
    names: HashMap<String, FileType>,
    /// By what a name ends in, such as `.tar.gz`.
    endings: HashMap<String, FileType>,
    /// By any other pattern, such as `readme*`.
    patterns: Vec<(Pattern, FileType)>,
    /// The icons of types that name one of their own.
    icons: HashMap<String, String>,
    /// The icons of the kind of file a type is, such as `x-office-document`.
    generic: HashMap<String, String>,
    families: Families,
}

/// A type, and how well the pattern that gives it fits.
#[derive(Clone, Debug)]
struct FileType {
    name: String,
    /// The pattern's weight, and then its length.
    fit: (u32, usize),
    /// Whether only a name in the pattern's own case has the type.
    is_cased: bool,
}

impl FileTypes {
    /// What a file of no known type is drawn as.
    const PLAIN: &'static str = "text-x-generic";

    /// Those of the person and of the computer.
    #[must_use]
    pub fn installed() -> Self {
        let folders: Vec<_> = data_dirs().iter().map(|dir| dir.join("mime")).collect();
        Self::read(&folders)
    }

    /// Those in `folders`, such as `/usr/share/mime`, the first being the one
    /// that counts where two disagree.
    #[must_use]
    pub fn read(folders: &[PathBuf]) -> Self {
        let mut types = Self::default();
        for folder in folders {
            for line in Self::lines(&folder.join("globs2")) {
                types.add(&line);
            }
            for line in Self::lines(&folder.join("subclasses")) {
                types.families.add_parent(&line);
            }
            for line in Self::lines(&folder.join("aliases")) {
                types.families.add_name(&line);
            }
            for (file, icons) in [
                ("icons", &mut types.icons),
                ("generic-icons", &mut types.generic),
            ] {
                for line in Self::lines(&folder.join(file)) {
                    if let Some((name, icon)) = line.split_once(':') {
                        let icon = icon.to_owned();
                        icons.entry(name.to_owned()).or_insert(icon);
                    }
                }
            }
        }
        types
    }

    /// The names of the icons for a file of `kind`, the one that says most
    /// first. The last for a name is that of any file.
    #[must_use]
    pub fn icons(&self, kind: FileKind<'_>) -> Vec<String> {
        match kind {
            FileKind::Folder => vec!["folder".to_owned()],
            FileKind::Link => vec!["inode-symlink".to_owned()],
            FileKind::Named(name) => self.named(name).collect(),
        }
    }

    fn named(&self, name: &str) -> impl Iterator<Item = String> + use<> {
        let icons = self.of(name).map(|kind| {
            let own = self.icons.get(kind).cloned();
            let generic = self.generic.get(kind).cloned();
            let family = kind.split('/').next().unwrap_or(kind);
            [
                own.unwrap_or_else(|| kind.replace('/', "-")),
                generic.unwrap_or_else(|| format!("{family}-x-generic")),
            ]
        });
        let plain = [Self::PLAIN.to_owned()];
        icons.into_iter().flatten().chain(plain)
    }

    /// The type of the file `name`, such as `text/markdown`.
    #[must_use]
    pub fn of(&self, name: &str) -> Option<&str> {
        self.best(name, true)
            .or_else(|| self.best(&name.to_lowercase(), false))
    }

    /// Whether the type `kind` is `wanted` or a kind of it, as Markdown is of
    /// text. `wanted` may be all of a family, such as `image/*`.
    #[must_use]
    pub fn is_a(&self, kind: &str, wanted: &str) -> bool {
        self.families.is_a(kind, wanted)
    }

    /// The type that fits `name` best, which is written `as_is` or in
    /// lower case.
    fn best(&self, name: &str, as_is: bool) -> Option<&str> {
        let ends = name.char_indices().map(|(start, _)| &name[start..]);
        let patterns = self.patterns.iter();
        self.names
            .get(name)
            .into_iter()
            .chain(ends.filter_map(|end| self.endings.get(end)))
            .chain(patterns.filter_map(|(pattern, kind)| pattern.matches(name).then_some(kind)))
            .filter(|kind| as_is || !kind.is_cased)
            .max_by_key(|kind| kind.fit)
            .map(|kind| kind.name.as_str())
    }

    /// Adds a line of `globs2`: weight, type, pattern and perhaps flags.
    fn add(&mut self, line: &str) {
        let mut fields = line.splitn(4, ':');
        let (Some(weight), Some(name), Some(pattern)) =
            (fields.next(), fields.next(), fields.next())
        else {
            return;
        };
        let Ok(weight) = weight.parse() else {
            return;
        };
        let flags = fields.next().unwrap_or_default();
        let kind = FileType {
            name: name.to_owned(),
            fit: (weight, pattern.len()),
            is_cased: flags.split(',').any(|flag| flag == "cs"),
        };
        let end = pattern.strip_prefix('*');
        let text = end.unwrap_or(pattern);
        if text.contains(['*', '?', '[']) {
            let pattern = Pattern::new(pattern);
            self.patterns.extend(pattern.map(|pattern| (pattern, kind)));
            return;
        }
        let same = match end {
            Some(_) => &mut self.endings,
            None => &mut self.names,
        };
        let known = same.entry(text.to_owned()).or_insert_with(|| kind.clone());
        if known.fit < kind.fit {
            *known = kind;
        }
    }

    /// The lines of `file` that are no comments; none when it is not there.
    fn lines(file: &Path) -> Vec<String> {
        let text = fs::read_to_string(file).unwrap_or_default();
        let lines = text.lines().filter(|line| !line.starts_with('#'));
        lines.map(str::to_owned).collect()
    }
}
