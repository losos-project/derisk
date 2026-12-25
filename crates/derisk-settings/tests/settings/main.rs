//! The Settings library from the outside, one module per subject.

mod backup;
mod browsers;
mod file;
mod flatpak;
mod pages;
mod power;
mod privacy;
mod programs;
mod shortcuts;
mod theme;
mod users;
mod wallpaper;

use std::path::PathBuf;

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("derisk-settings-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}
