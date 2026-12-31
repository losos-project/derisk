//! The icon directories, and the best file for an icon in one theme.

use std::path::{Path, PathBuf};

use derisk_sys::fs;

/// The folders of the person's and the computer's data, such as
/// `/usr/share`, in XDG precedence order.
pub(crate) fn data_dirs() -> Vec<PathBuf> {
    let home = derisk_sys::env::var_os("HOME").map(PathBuf::from);
    let data_home = derisk_sys::env::var_os("XDG_DATA_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| home.map(|h| h.join(".local/share")));
    let data_dirs = derisk_sys::env::var("XDG_DATA_DIRS")
        .ok()
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| "/usr/local/share:/usr/share".to_owned());
    data_home
        .into_iter()
        .chain(
            data_dirs
                .split(':')
                .filter(|d| !d.is_empty())
                .map(PathBuf::from),
        )
        .collect()
}

/// `icons` and `pixmaps` roots in XDG precedence order.
pub(crate) fn roots() -> (Vec<PathBuf>, Vec<PathBuf>) {
    let home = derisk_sys::env::var_os("HOME").map(PathBuf::from);
    let data = data_dirs();
    let icons = home
        .map(|h| h.join(".icons"))
        .into_iter()
        .chain(data.iter().map(|d| d.join("icons")))
        .collect();
    let pixmaps = data.iter().map(|d| d.join("pixmaps")).collect();
    (icons, pixmaps)
}

/// The nominal size of a theme directory such as `48x48`, `48x48@2` or
/// `48`, or `None` for `scalable` and anything else.
fn dir_size(name: &str) -> Option<u32> {
    let name = name.split('@').next().unwrap_or(name);
    name.split('x').next()?.parse().ok()
}

/// How well a file fits `want` pixels; lower is better. A PNG at least as
/// big scales down cleanly, an SVG renders at any size but is drawn with the
/// details that suit its own, and a smaller PNG would be blurry, so it is the
/// last resort.
fn fit(path: &Path, size: Option<u32>, want: u32) -> (u8, u32) {
    match (path.extension().and_then(|e| e.to_str()), size) {
        (Some("svg"), size) => (1, size.map_or(0, |n| n.abs_diff(want))),
        (_, Some(n)) if n >= want => (0, n - want),
        (_, Some(n)) => (2, want - n),
        (_, None) => (3, 0),
    }
}

/// Whether the icons in a theme's directory `dir` are colored at any size, as
/// those of apps and of their categories are.
fn is_of_pictures(dir: &Path) -> bool {
    let mut names = dir.iter().rev().take(2);
    names.any(|name| name == "apps" || name == "categories")
}

/// Every `<theme>/<a>/<b>/<name>.{png,svg}` under `theme`, which covers both
/// `48x48/apps` and `apps/48` layouts, scored by [`fit`]. With `small`, only
/// directories for 24 px or less count, closest to 16 px first, and none
/// [`is_of_pictures`].
pub(crate) fn in_theme(
    theme: &Path,
    name: &str,
    want: u32,
    small: bool,
    best: &mut Option<((u8, u32), PathBuf)>,
) {
    let Ok(outer) = fs::read_dir(theme) else {
        return;
    };
    for a in outer.filter_map(Result::ok) {
        let Ok(inner) = fs::read_dir(a.path()) else {
            continue;
        };
        let a_size = dir_size(&a.file_name().to_string_lossy());
        // Papirus since 2025 keeps its symbolic icons a level deeper, in
        // `16x16/symbolic/categories`, beside the colored `16x16/categories`.
        let dirs = inner.filter_map(Result::ok).flat_map(|b| {
            let nested = (b.file_name() == "symbolic")
                .then(|| fs::read_dir(b.path()).ok())
                .flatten()
                .into_iter()
                .flatten()
                .filter_map(Result::ok)
                .map(|c| (c.path(), a_size));
            let size = a_size.or_else(|| dir_size(&b.file_name().to_string_lossy()));
            std::iter::once((b.path(), size)).chain(nested)
        });
        for (dir, size) in dirs {
            if small && is_of_pictures(&dir) {
                continue;
            }
            for ext in ["png", "svg"] {
                let path = dir.join(format!("{name}.{ext}"));
                if !fs::is_file(&path) {
                    continue;
                }
                let score = match (small, size) {
                    (false, _) => fit(&path, size, want),
                    (true, Some(n)) if n <= 24 => (0, n.abs_diff(16)),
                    (true, _) => continue,
                };
                if best.as_ref().is_none_or(|(s, _)| score < *s) {
                    *best = Some((score, path));
                }
            }
        }
    }
}
