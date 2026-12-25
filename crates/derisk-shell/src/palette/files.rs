//! Files as the palette's plugins see them, and finding them by name.

use std::path::{Path, PathBuf};

use derisk_plugin::palette::{File, FileMatch};

/// An indexed path as the files plugin sees it, shown under `home` as
/// `~/...`. Asks the filesystem whether it is a folder, so it belongs where
/// the index is built, off the frame.
#[must_use]
pub fn file(path: &Path, home: Option<&Path>) -> File {
    let shown = match home.map(|h| path.strip_prefix(h)) {
        Some(Ok(rel)) => format!("~/{}", rel.display()),
        _ => path.display().to_string(),
    };
    File {
        path: path.display().to_string(),
        shown,
        folder: path.is_dir(),
    }
}

/// What the file index found, as the files plugin sees it, shown under
/// `home` as `~/...`.
#[must_use]
pub fn file_match(found: &derisk_index::Match, home: Option<&Path>) -> FileMatch {
    FileMatch {
        file: File {
            path: found.path.display().to_string(),
            shown: derisk_index::shown(&found.path, home),
            folder: found.folder,
        },
        line: found.line,
        snippet: found.snippet.clone(),
    }
}

/// Lists files and folders under `root` for the palette: at most `depth`
/// levels deep and `limit` paths, skipping hidden entries and symlinks.
///
/// Folders come before the files inside them, shallow before deep.
pub fn index_files(root: &Path, depth: usize, limit: usize) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut level = vec![root.to_path_buf()];
    for _ in 0..depth {
        let mut next = Vec::new();
        for dir in level {
            let Ok(read) = std::fs::read_dir(&dir) else {
                continue;
            };
            let mut children: Vec<_> = read
                .filter_map(Result::ok)
                .filter(|e| !e.file_name().to_string_lossy().starts_with('.'))
                .filter_map(|e| Some((e.path(), e.file_type().ok()?)))
                .filter(|(_, t)| !t.is_symlink())
                .collect();
            children.sort_by(|a, b| a.0.cmp(&b.0));
            for (path, kind) in children {
                if out.len() >= limit {
                    return out;
                }
                if kind.is_dir() {
                    next.push(path.clone());
                }
                out.push(path);
            }
        }
        level = next;
    }
    out
}
