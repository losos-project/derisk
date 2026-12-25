//! Keeping what was learned in a file.

use std::path::{Path, PathBuf};

use super::Predictor;

impl Predictor {
    /// `$XDG_DATA_HOME/derisk/keyboard-words` (or `~/.local/share/...`).
    pub fn default_path() -> Option<PathBuf> {
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
            .map(|d| d.join("derisk").join("keyboard-words"))
    }

    /// Writes what was learned: `word count` and `previous word count` lines.
    pub fn save(&mut self, path: &Path) -> std::io::Result<()> {
        let mut text = String::new();
        let mut words: Vec<_> = self.learned.iter().collect();
        words.sort();
        for (w, c) in words {
            text.push_str(&format!("{w} {c}\n"));
        }
        let mut pairs: Vec<_> = self.pairs.iter().collect();
        pairs.sort();
        for ((p, w), c) in pairs {
            text.push_str(&format!("{p} {w} {c}\n"));
        }
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        // Written aside and renamed, so a crash never leaves half a file.
        let tmp = path.with_extension("tmp");
        std::fs::write(&tmp, text)?;
        std::fs::rename(&tmp, path)?;
        self.dirty = false;
        Ok(())
    }

    /// Reads what [`Predictor::save`] wrote, ignoring lines it can't parse.
    pub fn load(&mut self, path: &Path) {
        let Ok(text) = std::fs::read_to_string(path) else {
            return;
        };
        for line in text.lines() {
            let parts: Vec<&str> = line.split_whitespace().collect();
            match parts.as_slice() {
                [w, c] => {
                    if let Ok(c) = c.parse() {
                        self.learned.insert((*w).to_owned(), c);
                        self.words.entry((*w).to_owned()).or_insert(0);
                    }
                }
                [p, w, c] => {
                    if let Ok(c) = c.parse() {
                        self.pairs.insert(((*p).to_owned(), (*w).to_owned()), c);
                    }
                }
                _ => {}
            }
        }
    }
}
