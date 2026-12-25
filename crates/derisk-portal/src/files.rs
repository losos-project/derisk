//! Files the portals hand out and take in: `file://` URIs, where
//! screenshots are kept, and the copy of a picture an app makes the
//! wallpaper.

mod uri;

use std::{
    fs, io,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

pub use uri::{path_from_uri, uri_from_path};

/// The extension for a picture the wallpaper can show, from its first
/// bytes rather than its name: a file from an app's sandbox can be called
/// anything.
#[must_use]
pub fn image_extension(head: &[u8]) -> Option<&'static str> {
    if head.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("png")
    } else if head.starts_with(&[0xff, 0xd8, 0xff]) {
        Some("jpg")
    } else if head.len() >= 12 && &head[..4] == b"RIFF" && &head[8..12] == b"WEBP" {
        Some("webp")
    } else {
        None
    }
}

/// The user's pictures folder: `XDG_PICTURES_DIR` from
/// `user-dirs.dirs` under `config`, else `~/Pictures`.
#[must_use]
pub fn pictures_dir(home: &Path, config: &Path) -> PathBuf {
    let dirs = fs::read_to_string(config.join("user-dirs.dirs")).unwrap_or_default();
    for line in dirs.lines() {
        let Some(value) = line.trim().strip_prefix("XDG_PICTURES_DIR=") else {
            continue;
        };
        let value = value.trim().trim_matches('"');
        let path = match value.strip_prefix("$HOME") {
            Some(rest) => home.join(rest.trim_start_matches('/')),
            None => PathBuf::from(value),
        };
        // xdg-user-dirs sets an unused folder to $HOME itself; screenshots
        // do not belong loose in there.
        if path.is_absolute() && path != home {
            return path;
        }
    }
    home.join("Pictures")
}

/// `$HOME` and `$XDG_CONFIG_HOME` (default `~/.config`).
pub fn home_and_config() -> Option<(PathBuf, PathBuf)> {
    let home = PathBuf::from(std::env::var_os("HOME")?);
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| home.join(".config"));
    Some((home, config))
}

/// `$XDG_DATA_HOME` (default `~/.local/share`).
pub fn data_home() -> Option<PathBuf> {
    std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| Some(PathBuf::from(std::env::var_os("HOME")?).join(".local/share")))
}

/// The UTC date and time `seconds` after the epoch, as
/// `2026-10-05 07:48:09`. Howard Hinnant's `civil_from_days`.
#[must_use]
pub fn utc_timestamp(seconds: u64) -> String {
    let days = (seconds / 86_400).cast_signed();
    let rem = seconds % 86_400;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02}:{:02}",
        rem / 3600,
        rem / 60 % 60,
        rem % 60
    )
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// Copies the session's screenshot into `Screenshots` under `pictures`, where it
/// outlives the few the session keeps, and returns the copy.
///
/// # Errors
/// When the folder cannot be made or the file cannot be copied.
pub fn keep_screenshot(capture: &Path, pictures: &Path) -> io::Result<PathBuf> {
    let dir = pictures.join("Screenshots");
    fs::create_dir_all(&dir)?;
    let stamp = utc_timestamp(now());
    let mut path = dir.join(format!("Screenshot from {stamp}.png"));
    let mut n = 1;
    while path.exists() {
        n += 1;
        path = dir.join(format!("Screenshot from {stamp} ({n}).png"));
    }
    fs::copy(capture, &path)?;
    Ok(path)
}

/// Copies `picture` into `dir` as the wallpaper, under a new name each time, and
/// removes the previous portal wallpaper.
///
/// # Errors
/// When `picture` is not a PNG, JPEG or WebP picture, or cannot be read or copied.
pub fn install_wallpaper(picture: &Path, dir: &Path) -> io::Result<PathBuf> {
    // The copy is what the settings name: a file an app passed may be in its
    // sandbox or the document portal and gone later.
    let bytes = fs::read(picture)?;
    let ext = image_extension(&bytes).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "not a PNG, JPEG or WebP picture",
        )
    })?;
    fs::create_dir_all(dir)?;
    // The session reloads the wallpaper when the setting changes, so the name
    // must.
    let path = dir.join(format!("portal-{}.{ext}", now()));
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(".tmp");
    fs::write(&temporary, &bytes)?;
    fs::rename(&temporary, &path)?;
    for entry in fs::read_dir(dir)?.flatten() {
        let old = entry.path();
        let ours = old
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.starts_with("portal-"));
        if ours && old != path {
            let _ = fs::remove_file(old);
        }
    }
    Ok(path)
}
