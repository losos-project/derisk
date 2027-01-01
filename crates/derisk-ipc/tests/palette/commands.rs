//! Commands: the apps' menus and the session's.

use derisk_actions::{
    action::Action,
    menu::{Menu, MenuEntry},
    systemd::SessionOp,
};
use derisk_shell::{
    palette::{self, Category, Entry, History},
    shell::Shell,
};

use super::shell;

/// Whether `entry` is of the focused window's menus, and not of the row of
/// an app's actions, which goes to the app's window first.
fn is_focused(entry: &Entry) -> bool {
    entry.category == Category::AppCommand
        && !matches!(entry.actions.first(), Some(Action::Focus { .. }))
}

#[test]
fn app_menus_become_palette_commands() {
    let mut shell = shell();
    let (w, _) = shell.map_window("editor", "notes.txt");
    shell.menus.register(
        w.get(),
        vec![Menu {
            title: "File".into(),
            entries: vec![
                MenuEntry::item("save", "Save").with_shortcut("Ctrl+S"),
                MenuEntry::Submenu {
                    label: "Export".into(),
                    entries: vec![MenuEntry::item("pdf", "As PDF")],
                },
                MenuEntry::Item {
                    id: "print".into(),
                    label: "Print".into(),
                    shortcut: None,
                    enabled: false,
                    checked: None,
                },
            ],
        }],
    );
    let entries = palette::entries(&shell, &[], &[]);
    let app: Vec<&Entry> = entries.iter().filter(|e| is_focused(e)).collect();
    assert_eq!(app.len(), 2, "disabled items are left out");
    assert_eq!(app[0].title, "Save");
    assert_eq!(app[0].shortcut.as_deref(), Some("Ctrl+S"));
    assert_eq!(app[1].detail, "Editor · File › Export › As PDF");

    let hits = palette::search(&entries, "> export pdf", &History::default());
    let effects = shell
        .run(entries[hits[0]].actions.clone())
        .into_result()
        .unwrap();
    assert_eq!(
        serde_json::to_value(&effects).unwrap(),
        serde_json::json!([{"effect": "menu_activated", "window": w.get(), "item": "pdf"}])
    );
}

#[test]
fn registering_again_replaces_the_palette_commands() {
    let mut shell = shell();
    let (w, _) = shell.map_window("uranium", "Uranium");
    let tabs = |titles: &[&str]| {
        vec![Menu {
            title: "Tabs".into(),
            entries: titles
                .iter()
                .map(|t| MenuEntry::item(format!("switch {t}"), format!("Switch to {t}")))
                .collect(),
        }]
    };
    let commands = |shell: &Shell| -> Vec<String> {
        palette::entries(shell, &[], &[])
            .into_iter()
            .filter(is_focused)
            .map(|e| e.title)
            .collect()
    };
    derisk_ipc::ipc::register_menu(&mut shell, 1, w.get(), tabs(&["News", "Mail"])).unwrap();
    assert_eq!(commands(&shell), ["Switch to News", "Switch to Mail"]);
    // The palette builds its list from the registry every frame, so an
    // open palette shows the new tabs on the next one.
    derisk_ipc::ipc::register_menu(&mut shell, 1, w.get(), tabs(&["Mail"])).unwrap();
    assert_eq!(commands(&shell), ["Switch to Mail"]);
    shell.menus.disown(1);
    assert_eq!(commands(&shell).len(), 0);
}

#[test]
fn destructive_session_commands_need_confirmation() {
    let entries = palette::entries(&shell(), &[], &[]);
    let by_title = |t: &str| entries.iter().find(|e| e.title == t).unwrap();
    assert!(by_title("Shut Down").confirm);
    assert!(by_title("Log Out").confirm);
    assert!(!by_title("Lock Screen").confirm);
    assert_eq!(
        by_title("Shut Down").actions,
        [Action::Session {
            op: SessionOp::PowerOff,
            confirmed: true
        }]
    );
    let ask = palette::ask("reboot");
    assert!(ask.confirm);
}

#[test]
fn hibernate_is_offered_only_where_logind_can() {
    let mut shell = shell();
    let has = |shell: &Shell| {
        palette::entries(shell, &[], &[])
            .iter()
            .any(|e| e.title == "Hibernate")
    };
    assert!(!has(&shell));
    shell.can.hibernate = true;
    assert!(has(&shell));
    let hibernate = palette::entries(&shell, &[], &[])
        .into_iter()
        .find(|e| e.title == "Hibernate")
        .unwrap();
    assert!(hibernate.hibernates());
    assert!(!hibernate.confirm);

    // One catalog, kept between frames, follows the answer as it changes.
    let mut catalog = palette::Catalog::default();
    let view = palette::view(&shell, &[]);
    let count = |catalog: &mut palette::Catalog, hibernate| {
        let can = palette::Can {
            hibernate,
            ..palette::Can::default()
        };
        catalog
            .entries(palette::plugins(), &view, &[], can)
            .iter()
            .filter(|e| e.hibernates())
            .count()
    };
    assert_eq!(count(&mut catalog, true), 1);
    assert_eq!(count(&mut catalog, false), 0);
    assert_eq!(count(&mut catalog, true), 1);
}
