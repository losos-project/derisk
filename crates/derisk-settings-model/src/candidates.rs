//! The files the Wallpaper page offers.

use std::path::{Path, PathBuf};

use crate::model::{Wallpaper, WallpaperKind};

/// Picture extensions the session can decode.
pub const IMAGE_EXTENSIONS: [&str; 4] = ["png", "jpg", "jpeg", "webp"];

/// Video extensions offered in the file list. ffmpeg plays more; any path
/// typed in works.
const VIDEO_EXTENSIONS: [&str; 5] = ["mp4", "webm", "mkv", "mov", "gif"];

/// Where pictures and videos usually live: the user's Pictures and Videos
/// folders, and `backgrounds` under each `$XDG_DATA_DIRS` entry.
pub fn wallpaper_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(home) = derisk_sys::env::var_os("HOME").map(PathBuf::from) {
        dirs.extend(["Pictures", "Videos"].map(|d| home.join(d)));
    }
    dirs.extend(Wallpaper::folder());
    let data = derisk_sys::env::var("XDG_DATA_DIRS")
        .unwrap_or_else(|_| "/usr/local/share:/usr/share".to_owned());
    dirs.extend(
        data.split(':')
            .filter(|d| Path::new(d).is_absolute())
            .map(|d| Path::new(d).join("backgrounds")),
    );
    dirs
}

/// Files of `kind` (or folders holding pictures, for a slideshow) directly
/// inside `dirs`, sorted, at most 200.
#[must_use]
pub fn candidates(kind: WallpaperKind, dirs: &[PathBuf]) -> Vec<PathBuf> {
    let has_ext = |path: &Path, exts: &[&str]| {
        path.extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| exts.contains(&e.to_ascii_lowercase().as_str()))
    };
    let mut found: Vec<PathBuf> = Vec::new();
    for dir in dirs {
        if kind == WallpaperKind::Slideshow
            && let Some(true) = has_pictures(dir)
        {
            found.push(dir.clone());
        }
        let Ok(entries) = derisk_sys::fs::read_dir(dir) else {
            continue;
        };
        for path in entries.flatten().map(|e| e.path()) {
            let wanted = match kind {
                WallpaperKind::Image => has_ext(&path, &IMAGE_EXTENSIONS),
                WallpaperKind::Video => has_ext(&path, &VIDEO_EXTENSIONS),
                WallpaperKind::Slideshow => {
                    derisk_sys::fs::is_dir(&path) && has_pictures(&path) == Some(true)
                }
                _ => false,
            };
            if wanted {
                found.push(path);
            }
        }
    }
    found.sort();
    found.dedup();
    found.truncate(200);
    found
}

fn has_pictures(dir: &Path) -> Option<bool> {
    Some(derisk_sys::fs::read_dir(dir).ok()?.flatten().any(|e| {
        e.path()
            .extension()
            .and_then(|x| x.to_str())
            .is_some_and(|x| IMAGE_EXTENSIONS.contains(&x.to_ascii_lowercase().as_str()))
    }))
}
