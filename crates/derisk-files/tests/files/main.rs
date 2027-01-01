//! Files on real folders, each test in a temporary one of its own.

mod app;
mod browser;
mod fs_ops;
mod picking;
mod pins;
mod saving;
mod trash;

use std::{fs, path::PathBuf};

use derisk_files::{Browser, Trash};

struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("derisk-files-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn file(&self, name: &str, bytes: usize) -> PathBuf {
        let path = self.0.join(name);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(&path, vec![b'x'; bytes]).unwrap();
        path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn browser(dir: &TempDir) -> Browser {
    Browser::with_trash(&dir.0, Some(Trash::at(dir.0.join(".Trash")))).unwrap()
}

fn names(browser: &Browser) -> Vec<&str> {
    browser.visible().map(|e| e.name.as_str()).collect()
}
