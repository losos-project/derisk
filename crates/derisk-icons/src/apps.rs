//! Every app icon that the icon theme has, by name.

use std::path::{Path, PathBuf};

use derisk_sys::fs;

use crate::{current_theme, files::roots, theme_chain};

/// The names and files of the app icons in the set theme, those it inherits
/// and Papirus, the first one of a name being the one to draw. Not those that
/// apps install themselves.
#[must_use]
pub fn app_icons() -> Vec<(String, PathBuf)> {
    let (icons, _) = roots();
    app_icons_in(&icons, &theme_chain(&current_theme(), &icons))
}

/// [`app_icons`] in the given `icons` roots and `themes`.
#[must_use]
pub fn app_icons_in(icons: &[PathBuf], themes: &[String]) -> Vec<(String, PathBuf)> {
    // Large ones, in Papirus's layout and in Breeze's.
    let folders = ["64x64/apps", "scalable/apps", "apps/64", "apps/scalable"];
    let mut found = Vec::new();
    for theme in themes.iter().filter(|theme| *theme != "hicolor") {
        for root in icons {
            for folder in folders {
                add(&root.join(theme).join(folder), &mut found);
            }
        }
    }
    found
}

fn add(folder: &Path, found: &mut Vec<(String, PathBuf)>) {
    let Ok(files) = fs::read_dir(folder) else {
        return;
    };
    for file in files.filter_map(Result::ok) {
        let path = file.path();
        let is_picture = path.extension().is_some_and(|e| e == "svg" || e == "png");
        if let Some(name) = path.file_stem().filter(|_| is_picture) {
            found.push((name.to_string_lossy().into_owned(), path));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_set_themes_icons_come_first_and_apps_own_are_left_out() {
        let root = std::env::temp_dir().join(format!("derisk-app-icons-{}", std::process::id()));
        for file in [
            "Papirus/64x64/apps/vlc.svg",
            "Mine/scalable/apps/vlc.svg",
            "hicolor/64x64/apps/own.png",
            "Papirus/64x64/apps/notes.txt",
        ] {
            let path = root.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "").unwrap();
        }
        let themes = ["Mine", "hicolor", "Papirus"].map(str::to_owned);
        let found = app_icons_in(std::slice::from_ref(&root), &themes);
        let files = ["Mine/scalable/apps/vlc.svg", "Papirus/64x64/apps/vlc.svg"];
        let wanted = files.map(|file| ("vlc".to_owned(), root.join(file)));
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(found, wanted);
    }
}
