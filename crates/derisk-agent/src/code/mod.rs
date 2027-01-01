//! The code view's state: the project's files as a tree and the one file
//! open for editing, in the place the chat takes in the chat view, so
//! switching between talking to the agent and reading what it wrote keeps the
//! preview and the rest of the window still. The window draws it.

use derisk_words::t;
use std::{
    fs,
    path::{Path, PathBuf},
};

use miette::{Context as _, IntoDiagnostic as _, Result};

/// Folders nobody reads by hand, and which can hold more files than the tree
/// should list.
const SKIPPED: [&str; 4] = [".git", "target", "node_modules", ".flatpak-builder"];
/// Files larger than this open read-only: the editor lays out the whole text
/// every frame.
const EDITABLE_BYTES: u64 = 1024 * 1024;

/// One line of the file tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeRow {
    /// The file or folder.
    pub path: PathBuf,
    /// Its name.
    pub name: String,
    /// How many folders deep it is under the root.
    pub depth: usize,
    /// Whether it is a folder.
    pub is_dir: bool,
    /// Whether it is a folder the person opened.
    pub expanded: bool,
}

/// The file being edited.
pub struct OpenFile {
    /// Where it is.
    pub path: PathBuf,
    /// What the editor holds.
    pub text: String,
    /// What the file holds.
    pub saved: String,
    /// Why the file cannot be edited, if it cannot.
    pub read_only: Option<String>,
}

impl OpenFile {
    /// Whether the editor holds changes the file does not.
    #[must_use]
    pub fn dirty(&self) -> bool {
        self.read_only.is_none() && self.text != self.saved
    }
}

/// The project's code: its first folder as a tree, and a file open in it.
#[derive(Default)]
pub struct CodeView {
    root: Option<PathBuf>,
    /// Folders the person opened in the tree.
    expanded: Vec<PathBuf>,
    /// The file open in the editor.
    pub open: Option<OpenFile>,
}

impl CodeView {
    /// Shows `root`, forgetting what was open when the root changes.
    pub fn set_root(&mut self, root: Option<PathBuf>) {
        if self.root != root {
            *self = Self {
                root,
                ..Self::default()
            };
        }
    }

    /// The folder the tree starts at.
    #[must_use]
    pub fn root(&self) -> Option<&Path> {
        self.root.as_deref()
    }

    /// Whether the open file has changes that are not saved.
    #[must_use]
    pub fn has_unsaved_changes(&self) -> bool {
        self.open.as_ref().is_some_and(OpenFile::dirty)
    }

    /// The tree as the lines to draw: folders first, each alphabetically,
    /// with the open folders' entries under them.
    #[must_use]
    pub fn rows(&self) -> Vec<TreeRow> {
        let mut rows = Vec::new();
        if let Some(root) = &self.root {
            self.list_into(root, 0, &mut rows);
        }
        rows
    }

    fn list_into(&self, dir: &Path, depth: usize, rows: &mut Vec<TreeRow>) {
        let Ok(mut entries) = list(dir) else {
            return;
        };
        entries.sort_by(|(a, a_dir), (b, b_dir)| b_dir.cmp(a_dir).then_with(|| a.cmp(b)));
        for (path, is_dir) in entries {
            let expanded = is_dir && self.expanded.contains(&path);
            let name = path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default();
            rows.push(TreeRow {
                path: path.clone(),
                name,
                depth,
                is_dir,
                expanded,
            });
            if expanded {
                self.list_into(&path, depth + 1, rows);
            }
        }
    }

    /// Opens or closes the folder at `path`.
    pub fn toggle(&mut self, path: &Path) {
        if self.expanded.iter().any(|open| open == path) {
            self.expanded.retain(|open| open != path);
        } else {
            self.expanded.push(path.to_owned());
        }
    }

    /// Opens the file at `path` in the editor.
    ///
    /// # Errors
    ///
    /// Returns an error when the file cannot be read.
    pub fn open_file(&mut self, path: PathBuf) -> Result<()> {
        let size = fs::metadata(&path)
            .into_diagnostic()
            .with_context(|| format!("reading {}", path.display()))?
            .len();
        let bytes = fs::read(&path)
            .into_diagnostic()
            .with_context(|| format!("reading {}", path.display()))?;
        let (text, read_only) = match String::from_utf8(bytes) {
            Ok(text) if size <= EDITABLE_BYTES => (text, None),
            Ok(text) => (text, Some(t!("too large to edit here").to_owned())),
            Err(_) => (String::new(), Some(t!("not text").to_owned())),
        };
        self.open = Some(OpenFile {
            path,
            saved: text.clone(),
            text,
            read_only,
        });
        Ok(())
    }

    /// Writes the editor's text to the open file.
    ///
    /// # Errors
    ///
    /// Returns an error when the file cannot be written.
    pub fn save(&mut self) -> Result<()> {
        let Some(open) = self.open.as_mut().filter(|open| open.dirty()) else {
            return Ok(());
        };
        fs::write(&open.path, &open.text)
            .into_diagnostic()
            .with_context(|| format!("saving {}", open.path.display()))?;
        open.saved.clone_from(&open.text);
        Ok(())
    }
}

fn list(dir: &Path) -> Result<Vec<(PathBuf, bool)>> {
    let mut entries = Vec::new();
    for entry in fs::read_dir(dir)
        .into_diagnostic()
        .with_context(|| format!("listing {}", dir.display()))?
    {
        let entry = entry.into_diagnostic()?;
        let name = entry.file_name();
        if SKIPPED.iter().any(|skipped| name == *skipped) {
            continue;
        }
        entries.push((entry.path(), entry.file_type().into_diagnostic()?.is_dir()));
    }
    Ok(entries)
}

#[cfg(test)]
mod tests;
