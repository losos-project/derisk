//! Which apps are kept, how they are sorted, and searching them.

use derisk_store::{
    Category,
    category::{self, section_name},
};

use super::catalog;

#[test]
fn keeps_apps_once_with_their_stable_branch() {
    let catalog = catalog();
    let ids: Vec<&str> = catalog.apps().iter().map(derisk_store::App::id).collect();
    // No runtime, no add-on, no terminal program, Blaster once.
    assert_eq!(
        ids,
        [
            "org.example.Paint",
            "org.example.Blaster",
            "org.example.Chess",
            "org.example.Tunes",
        ]
    );
    assert_eq!(
        catalog.get("org.example.Blaster").unwrap().component.name,
        "Blaster"
    );
}

#[test]
fn sorts_apps_into_categories_from_all_they_say() {
    let catalog = catalog();
    let at = |id: &str| catalog.get(id).unwrap().categories.clone();
    assert_eq!(at("org.example.Paint"), [Category::Graphics]);
    // A game that also says Utility is a game first, and a utility too.
    assert_eq!(
        at("org.example.Blaster"),
        [Category::Games, Category::Utilities]
    );
    // Only an additional category: the main one it belongs under.
    assert_eq!(at("org.example.Chess"), [Category::Games]);
    // No categories: its keywords, name and summary decide.
    assert_eq!(at("org.example.Tunes"), [Category::AudioVideo]);

    let games: Vec<&str> = catalog
        .in_category(Category::Games, None)
        .map(derisk_store::App::id)
        .collect();
    assert_eq!(games, ["org.example.Blaster", "org.example.Chess"]);
    let arcade: Vec<&str> = catalog
        .in_category(Category::Games, Some("ArcadeGame"))
        .map(derisk_store::App::id)
        .collect();
    assert_eq!(arcade, ["org.example.Blaster"]);
    assert_eq!(
        catalog.sections(Category::Games, 1),
        [("ArcadeGame".to_owned(), 1), ("BoardGame".to_owned(), 1)]
    );
    assert_eq!(catalog.sections(Category::Games, 2).len(), 0);
    assert_eq!(catalog.count(Category::Science), 0);
    let paint = &catalog.get("org.example.Paint").unwrap().component;
    let sections: Vec<&str> = category::sections(paint, Category::Graphics).collect();
    assert_eq!(sections, ["RasterGraphics"]);
}

#[test]
fn names_sections_like_a_person_would() {
    assert_eq!(section_name("ArcadeGame"), "Arcade");
    assert_eq!(section_name("2DGraphics"), "2D Graphics");
    assert_eq!(section_name("RasterGraphics"), "Raster Graphics");
    assert_eq!(section_name("WebBrowser"), "Web Browsers");
    assert_eq!(section_name("IDE"), "IDEs");
    assert_eq!(section_name("Game"), "Game");
}

#[test]
fn no_two_sections_of_a_category_share_an_icon() {
    let sections = include_str!("../../src/category/freedesktop.rs");
    let (_, sections) = sections.split_once("fn related").unwrap();
    let sections = sections.split('"').skip(1).step_by(2);
    let sections: Vec<&str> = sections.collect();
    assert!(sections.len() > 90, "{}", sections.len());
    let none = Category::section_icon("Unheard of");
    for category in Category::ALL {
        let mut seen = vec![category.icon(), none];
        let here = |name: &&&str| Category::related(name).contains(&category);
        for name in sections.iter().filter(here) {
            let icon = Category::section_icon(name);
            assert!(!seen.contains(&icon), "{icon} again, for {name}");
            seen.push(icon);
        }
    }
}

#[test]
fn searches_names_first() {
    let catalog = catalog();
    let names = |q: &str| {
        catalog
            .search(q)
            .into_iter()
            .map(|a| a.component.name.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(names("paint"), ["Paint"]);
    assert_eq!(names("SKETCH"), ["Paint"]);
    assert_eq!(names("rocks"), ["Blaster"]);
    // Every word must be found somewhere.
    assert_eq!(names("paint rocks"), Vec::<String>::new());
    assert_eq!(names("   ").len(), 0);
}

#[test]
fn the_feed_is_the_newest_release_notes_first() {
    let catalog = catalog();
    let now = 1_792_222_000;
    let feed: Vec<(&str, &str)> = catalog
        .news(now, |_| true)
        .iter()
        .map(|n| (n.app.id(), n.release.version.as_str()))
        .collect();
    // Blaster's release from the future waits; Chess's has no notes.
    assert_eq!(
        feed,
        [("org.example.Blaster", "0.3"), ("org.example.Paint", "2.0")]
    );
    let mine = catalog.news(now, |a| a.id() == "org.example.Paint");
    assert_eq!(mine.len(), 1);
}
