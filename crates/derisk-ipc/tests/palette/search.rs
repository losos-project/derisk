//! Matching a query, narrowing it to a scope and ranking what it finds.

use derisk_shell::palette::{self, Category, History, Scope};

use super::{apps, open_three_workspaces, shell, titles};

#[test]
fn fuzzy_prefers_prefixes_and_word_starts() {
    assert!(palette::fuzzy("Text Editor", "xyz").is_none());
    let prefix = palette::fuzzy("Files", "fi").unwrap();
    let inside = palette::fuzzy("Profile", "fi").unwrap();
    assert!(prefix > inside);
    let word = palette::fuzzy("Text Editor", "ed").unwrap();
    let scattered = palette::fuzzy("Text Editor", "tr").unwrap();
    assert!(word > scattered);
    assert!(palette::fuzzy("System Monitor", "sysmon").is_some());
}

#[test]
fn search_spans_apps_windows_commands_and_workspaces() {
    let mut shell = shell();
    open_three_workspaces(&mut shell);
    shell.map_window("kitty", "~/src");
    let entries = palette::entries(&shell, &apps(), &[]);
    let found = |q: &str| titles(&entries, &palette::search(&entries, q, &History::default()));

    assert_eq!(found("text")[0], "Text Editor");
    assert_eq!(found("@src")[0], "~/src");
    assert!(found("~/src").is_empty(), "~ searches files");
    assert_eq!(found("maxim")[0], "Maximize");
    assert!(found("workspace 3").contains(&"Go to Workspace 3".to_owned()));
    assert!(found("workspace 3").contains(&"Move Window to Workspace 3".to_owned()));
    assert!(found("workspace 4").is_empty(), "only open workspaces");
    assert_eq!(found("new workspace")[0], "Move Window to New Workspace");
    assert_eq!(found("lock")[0], "Lock Screen");
}

#[test]
fn scopes_narrow_the_search() {
    assert_eq!(palette::scope("> tile"), (Scope::Commands, "tile"));
    assert_eq!(palette::scope("@fire"), (Scope::Windows, "fire"));
    assert_eq!(palette::scope("~/notes"), (Scope::Files, "notes"));
    assert_eq!(palette::scope("? open kitty"), (Scope::Ask, "open kitty"));
    assert_eq!(palette::scope(" files "), (Scope::All, "files"));

    let mut shell = shell();
    shell.map_window("files", "Files");
    let entries = palette::entries(&shell, &apps(), &[]);
    let windows = palette::search(&entries, "@files", &History::default());
    assert!(
        windows
            .iter()
            .all(|&i| entries[i].category == Category::Window)
    );
    let commands = palette::search(&entries, ">", &History::default());
    assert!(!commands.is_empty());
    assert!(
        commands
            .iter()
            .all(|&i| entries[i].category != Category::App)
    );
}

#[test]
fn history_lifts_frequent_picks() {
    let entries = palette::entries(&shell(), &apps(), &[]);
    let mut history = History::default();
    let first = |h: &History| titles(&entries, &palette::search(&entries, "s", h))[0].clone();
    let before = first(&history);
    let pick = entries.iter().find(|e| e.title == "Shut Down").unwrap();
    assert_ne!(before, "Shut Down");
    for _ in 0..3 {
        history.record(pick);
    }
    assert_eq!(first(&history), "Shut Down");
}
