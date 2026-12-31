//! Which apps are shown with a picture of the icon theme.

use std::{path::PathBuf, sync::Arc};

use derisk_store::{
    App, Catalog, Known, Remote, Shelves, Themed,
    appstream::{self, Component, Language},
};

struct Shop {
    catalog: Catalog,
    shelves: Shelves,
}

impl Shop {
    fn app(id: &str, name: &str, home: &str) -> String {
        let bundle = match id.split_once('/') {
            Some(_) => format!("<bundle type=\"losos-catalogues\">{id}</bundle>"),
            None => format!("<bundle type=\"flatpak\">app/{id}/x86_64/stable</bundle>"),
        };
        format!(
            "<component type=\"desktop-application\"><id>{id}</id><name>{name}</name>\
             <url type=\"homepage\">{home}</url>{bundle}</component>"
        )
    }

    fn read(apps: &[(&str, &str, &str)]) -> Vec<Component> {
        let apps: String = apps.iter().map(|(a, b, c)| Self::app(a, b, c)).collect();
        let xml = format!("<components>{apps}</components>");
        appstream::parse(xml.as_bytes(), &Language::new("C")).unwrap()
    }

    /// The picture of the app `id`, by its name in a theme with `icons`.
    fn picture(&self, icons: &[&str], id: &str) -> Option<String> {
        let file = |name: &&str| {
            (
                (*name).to_owned(),
                PathBuf::from(format!("/none/{name}.svg")),
            )
        };
        let themed = Themed::new(icons.iter().map(file));
        let known = Known::new(Some(&self.catalog), Some(&self.shelves));
        let app = self.catalog.get(id).or_else(|| self.shelves.get(id));
        let picture = themed.picture(app.unwrap(), &known)?;
        let file = themed.file(&picture).unwrap();
        Some(file.file_stem()?.to_string_lossy().into_owned())
    }
}

#[test]
fn an_app_has_the_themes_picture_when_its_maker_fits() {
    let shop = Shop {
        catalog: Catalog::new(Shop::read(&[
            (
                "org.example.Peek",
                "Peek",
                "https://github.com/someone/peek",
            ),
            (
                "org.example.Paint",
                "Tux Paint",
                "https://paint.example.org/",
            ),
        ])),
        shelves: Shelves::new(Shop::read(&[
            (
                "fdroid/com.other.peek",
                "Peek",
                "https://github.com/other/peek",
            ),
            ("fdroid/org.example.paint", "Tux Paint: Draw", ""),
            ("fdroid/com.other.notes", "Notes", "https://notes.other.com"),
            ("winget/Maker.Editor", "Editor", ""),
            ("winget/One.Timer", "Timer", ""),
            ("winget/Two.Timer", "Timer", ""),
        ])),
    };
    let icons = [
        "org.example.peek",
        "peek",
        "tuxpaint",
        "notes",
        "editor",
        "timer",
    ];
    let picture = |id| shop.picture(&icons, id);
    // By its ID, and by its name.
    assert_eq!(picture("org.example.Peek").unwrap(), "org.example.peek");
    assert_eq!(picture("org.example.Paint").unwrap(), "tuxpaint");
    // The same app for Android, and another one with the same name.
    assert_eq!(picture("fdroid/org.example.paint").unwrap(), "tuxpaint");
    assert_eq!(picture("fdroid/com.other.peek"), None);
    assert_eq!(picture("fdroid/com.other.notes"), None);
    // The theme is one of desktop apps, unless two share the name.
    assert_eq!(picture("winget/Maker.Editor").unwrap(), "editor");
    assert_eq!(picture("winget/One.Timer"), None);
}

#[test]
fn a_mac_app_has_the_linux_apps_icon() {
    let icon = "<icon type=\"cached\" width=\"64\" height=\"64\">org.example.Draw.png</icon>";
    let flathub = Shop::app("org.example.Draw", "Draw", "https://draw.example.org");
    let flathub = flathub.replace("<bundle", &format!("{icon}<bundle"));
    let xml = format!("<components>{flathub}</components>");
    let catalog = appstream::parse(xml.as_bytes(), &Language::new("C")).unwrap();
    let shelves = Shelves::new(Shop::read(&[
        ("homebrew/draw", "Draw", "https://example.org/mac"),
        ("homebrew/draw-2", "Draw", "https://elsewhere.net"),
    ]));
    let remote = Arc::new(Remote::default());
    let listed = |app| App::listed(app, &remote, "/apps");
    let catalog = Catalog::new(catalog.into_iter().map(listed));
    let known = Known::new(Some(&catalog), Some(&shelves));
    let icon = |id| known.icon(shelves.get(id).unwrap());
    assert_eq!(
        icon("homebrew/draw"),
        Some("/apps/icons/64x64/org.example.Draw.png".into())
    );
    assert_eq!(icon("homebrew/draw-2"), None);
}
