use std::collections::BTreeSet;

use derisk_apps::{APPS, CALCULATOR, EDITOR, FILES, find, named};

#[test]
fn catalog_ids_are_unique() {
    let ids: BTreeSet<_> = APPS.iter().map(|app| app.id).collect();
    assert_eq!(ids.len(), APPS.len());
    for app in &APPS {
        assert_eq!(find(app.id).unwrap().name, app.name);
        assert_eq!(find(&app.desktop_id()).unwrap().id, app.id);
    }
    assert!(find("org.derisk.nope").is_none());
}

#[test]
fn apps_answer_to_their_names() {
    for name in ["files", "Files", "org.derisk.files.desktop", " files "] {
        assert_eq!(named(name).unwrap().id, FILES, "{name}");
    }
    for name in ["text editor", "TextEditor", "editor"] {
        assert_eq!(named(name).unwrap().id, EDITOR, "{name}");
    }
    assert!(named("firefox").is_none());
}

#[test]
fn search_matches_names_summaries_and_keywords() {
    let hits = |q: &str| {
        APPS.iter()
            .filter(|a| a.matches(q))
            .map(|a| a.id)
            .collect::<Vec<_>>()
    };
    assert_eq!(hits("task manager"), ["org.derisk.monitor"]);
    assert_eq!(hits("FOLDER"), [FILES]);
    assert_eq!(hits("math"), [CALCULATOR]);
    assert_eq!(hits("  ").len(), APPS.len());
}

#[test]
fn every_listed_action_has_its_group() {
    for app in &APPS {
        let actions = app
            .desktop_file
            .lines()
            .find_map(|line| line.strip_prefix("Actions="))
            .unwrap_or_default();
        for action in actions.split(';').filter(|a| !a.is_empty()) {
            let group = format!("[Desktop Action {action}]");
            assert!(app.desktop_file.contains(&group), "{} {group}", app.id);
        }
    }
    // Settings' System page, where updates are chosen, was missing from its
    // list once, so the palette could not reach it.
    let settings = find("org.derisk.settings").unwrap();
    assert!(settings.desktop_file.contains(";system;"));
}
