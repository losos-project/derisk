//! The Store's sidebar has the sections of a category, and the categories of
//! another system's apps, in accordions.

use std::sync::Arc;

use derisk_gpui_apps::store::Store;
use derisk_gpui_kit::reading::{Screen, Sealed};
use derisk_store::{
    Catalog, Offer, Shelves, Source, StoreModel,
    appstream::{Component, Kind},
    flatpak::{Failed, Flatpak, Stop},
};
use gpui::{AppContext as _, Keystroke};

/// A computer that flatpak does not run on.
struct Without;

impl Flatpak for Without {
    fn run(&self, _: &[&str], _: &Stop, _: &mut dyn FnMut(&str)) -> Result<String, String> {
        Err("no flatpak".into())
    }

    fn read(&self, _: &str) -> Result<Vec<u8>, String> {
        Err("no flatpak".into())
    }

    fn fetch(&self, _: &str) -> Result<Vec<u8>, String> {
        Err("no flatpak".into())
    }

    fn open(&self, _: &str, _: Failed) -> Result<(), String> {
        Err("no flatpak".into())
    }

    fn put(&self, _: &str, _: &[u8]) -> Result<String, String> {
        Err("no flatpak".into())
    }
}

/// The Store in a window of its own, with four games, one of them a board
/// game, and two Android apps.
struct Opened(Screen<Store>);

impl Opened {
    fn new(width: f32) -> Self {
        let app = |name: &str, categories: &[&str]| Component {
            id: format!("org.example.{name}"),
            kind: Kind::Desktop,
            name: name.to_owned(),
            categories: categories.iter().map(|&name| name.to_owned()).collect(),
            bundle: Some(format!("app/org.example.{name}/x86_64/stable")),
            ..Component::default()
        };
        let android = |name: &str, category: &str| Component {
            offer: Some(Box::new(Offer {
                source: Source::FDroid,
                ..Offer::default()
            })),
            ..app(name, &[category])
        };
        let linux = [
            app("Blaster", &["Game", "ArcadeGame"]),
            app("Jumper", &["Game", "ArcadeGame"]),
            app("Racer", &["Game", "ArcadeGame"]),
            app("Chess", &["Game", "BoardGame"]),
        ];
        let phone = [android("Maps", "Education"), android("Notes", "Office")];
        let mut model = StoreModel::on(Arc::new(Without), |_, _| Err("no network".into()));
        model.catalog = Some(Arc::new(Catalog::new(linux)));
        model.stores.shelves = Some(Arc::new(Shelves::new(phone)));
        let screen = Screen::open(width, |window, cx| {
            cx.new(|cx| Store::on(model, window, cx))
        });
        Self(screen.unwrap())
    }

    fn shows(&mut self, line: &str) -> bool {
        self.0.lines().unwrap().iter().any(|shown| shown == line)
    }

    /// Presses an entry of the sidebar, as the page may have its name too.
    fn press(&mut self, line: &str) {
        assert!(self.0.press_last(line).unwrap(), "{:#?}", self.0.lines());
    }
}

#[test]
fn a_category_unfolds_its_sections() {
    Sealed::run("a_category_unfolds_its_sections", |_| {
        let mut store = Opened::new(1000.0);
        assert!(!store.shows("Arcade"), "it is folded at first");
        store.press("Games");
        assert!(store.shows("Arcade") && store.shows("4 apps"));
        assert!(!store.shows("Board"), "one app is too few for a section");
        store.press("Arcade");
        assert!(store.shows("Arcade · 3 apps") && !store.shows("Chess"));
        store.press("All");
        assert!(store.shows("4 apps") && store.shows("Chess"));
    });
}

#[test]
fn folding_a_category_stays_on_its_page() {
    Sealed::run("folding_a_category_stays_on_its_page", |_| {
        let mut store = Opened::new(1000.0);
        store.press("Games");
        store.press("Arcade");
        store.press("Games");
        assert!(!store.shows("Arcade") && store.shows("Arcade · 3 apps"));
        store.press("Games");
        assert!(store.shows("Arcade") && store.shows("Arcade · 3 apps"));
        // Sections do not stack up on the way back.
        let key = Keystroke::parse("alt-left").unwrap();
        store.0.press_key(key).unwrap();
        assert!(!store.shows("Arcade · 3 apps") && !store.shows("4 apps"));
        assert!(store.shows("Arcade"), "what was unfolded stays so");
    });
}

#[test]
fn a_system_unfolds_the_categories_of_its_apps() {
    Sealed::run("a_system_unfolds_the_categories_of_its_apps", |_| {
        let mut store = Opened::new(1000.0);
        assert!(!store.shows("Productivity"), "no app for Linux is in it");
        store.press("Android");
        assert!(store.shows("2 apps"));
        store.press("Productivity");
        assert!(store.shows("Productivity · 1 app") && !store.shows("Maps"));
        store.press("iPhone");
        assert!(!store.shows("2 apps"), "a system without a list opens");
    });
}

#[test]
fn a_narrow_window_keeps_the_sidebar_open_to_pick_a_section() {
    let name = "a_narrow_window_keeps_the_sidebar_open_to_pick_a_section";
    Sealed::run(name, |_| {
        let mut store = Opened::new(390.0);
        store.press("Explore");
        store.press("Games");
        assert!(store.shows("Installed"), "the sidebar is still open");
        store.press("Arcade");
        assert!(!store.shows("Installed"), "it is folded");
        assert!(store.shows("Arcade · 3 apps"));
        assert!(store.shows("Arcade"), "the bar says what is open");
    });
}
