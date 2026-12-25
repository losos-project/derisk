//! The default browser in `mimeapps.list`, which every app that opens a link
//! reads.

use std::{
    io,
    path::{Path, PathBuf},
};

use derisk_sys::fs;

/// The MIME types a browser takes over as the default.
const BROWSER_TYPES: [&str; 4] = [
    "x-scheme-handler/http",
    "x-scheme-handler/https",
    "text/html",
    "application/xhtml+xml",
];

/// `mimeapps.list` with `id` as the default for links and web pages.
/// Everything else in the file stays as it was.
#[must_use]
pub fn with_default_browser(text: &str, id: &str) -> String {
    let mut out = String::new();
    let mut in_defaults = false;
    let mut written = false;
    let write = |out: &mut String| {
        for mime in BROWSER_TYPES {
            out.extend([mime, "=", id, ";\n"]);
        }
    };
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            if in_defaults && !written {
                write(&mut out);
                written = true;
            }
            in_defaults = trimmed == "[Default Applications]";
        } else if in_defaults
            && trimmed
                .split_once('=')
                .is_some_and(|(k, _)| BROWSER_TYPES.contains(&k.trim()))
        {
            continue;
        }
        out.push_str(line);
        out.push('\n');
    }
    if in_defaults && !written {
        write(&mut out);
    } else if !written {
        if !out.is_empty() && !out.ends_with("\n\n") {
            out.push('\n');
        }
        out.push_str("[Default Applications]\n");
        write(&mut out);
    }
    out
}

/// `$XDG_CONFIG_HOME/mimeapps.list`, falling back to `~/.config`.
pub fn mimeapps_path() -> Option<PathBuf> {
    derisk_sys::env::var_os("XDG_CONFIG_HOME")
        .filter(|dir| Path::new(dir).is_absolute())
        .map(PathBuf::from)
        .or_else(|| derisk_sys::env::var_os("HOME").map(|h| Path::new(&h).join(".config")))
        .map(|dir| dir.join("mimeapps.list"))
}

/// Makes `id` the browser every app opens links with.
///
/// # Errors
/// When the file cannot be read or replaced.
pub fn apply_browser(path: &Path, id: &str) -> io::Result<()> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e),
    };
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let temporary = path.with_extension("list.tmp");
    fs::write(&temporary, with_default_browser(&text, id))?;
    fs::rename(&temporary, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_browser_replaces_only_its_own_lines() {
        let before = "[Added Associations]\ntext/html=old.desktop;\n\n\
                      [Default Applications]\ntext/html=old.desktop;\nimage/png=viewer.desktop;\n\n\
                      [Removed Associations]\n";
        let after = with_default_browser(before, "new.desktop");
        assert!(after.contains("[Added Associations]\ntext/html=old.desktop;\n"));
        assert!(after.contains("image/png=viewer.desktop;\n"));
        assert!(!after.contains("[Default Applications]\ntext/html=old.desktop"));
        for mime in BROWSER_TYPES {
            assert_eq!(after.matches(&format!("{mime}=new.desktop;")).count(), 1);
        }
        assert!(after.ends_with("[Removed Associations]\n"));
        let fresh = with_default_browser("", "new.desktop");
        assert!(fresh.starts_with("[Default Applications]\nx-scheme-handler/http=new.desktop;\n"));
        assert_eq!(with_default_browser(&fresh, "new.desktop"), fresh);
    }
}
