//! Rows that open more rows, like submenus.

use derisk_actions::action::Action;
use derisk_shell::{
    palette::{App, AppAction, Entry, Group, Owner},
    prompt::{Press, Prompt},
};

use crate::Open;

impl Open {
    /// A palette over two apps of this system's and three of Windows'.
    fn with_windows() -> Self {
        let app = |id: &str, name: &str| App {
            id: id.into(),
            name: name.into(),
            summary: String::new(),
            icon: "🖥".into(),
            keywords: id.into(),
            actions: Vec::new(),
        };
        let mut settings = app("settings", "Settings");
        settings.actions = ["Appearance", "Network", "Power"]
            .map(|name| AppAction {
                id: name.to_lowercase(),
                name: name.into(),
            })
            .into();
        let mut prompt = Prompt::default();
        prompt.apps = vec![
            settings,
            app("windows.notepad", "Notepad"),
            app("notes", "Notes"),
            app("windows.paint", "Paint"),
            app("windows.noter", "Noter"),
        ];
        let windows = Group {
            of: Owner::System {
                key: "windows".into(),
                icon: String::new(),
            },
            name: "Windows".into(),
        };
        let theirs = ["windows.notepad", "windows.paint", "windows.noter"];
        prompt.groups = theirs
            .map(|id| (id.to_owned(), windows.clone()))
            .into_iter()
            .collect();
        Self::new(prompt, |_| {})
    }

    fn rows(&mut self) -> Vec<Entry> {
        self.prompt.rows(&self.shell)
    }

    fn titles(&mut self) -> Vec<String> {
        self.rows().into_iter().map(|row| row.title).collect()
    }

    /// Opens the group called `name`.
    fn open_group(&mut self, name: &str) {
        let mut rows = self.rows().into_iter();
        let row = rows.find(|row| row.group.is_some() && row.title == name);
        let key = row.expect(name).key();
        assert_eq!(self.press(Press::Row(key)), []);
        assert_eq!(self.prompt.inside().unwrap().name, name);
    }
}

fn launches(app: &str) -> Action {
    Action::Launch { app: app.into() }
}

#[test]
fn another_systems_apps_are_one_row_that_opens_them() {
    let mut open = Open::with_windows();
    let rows = open.rows();
    let titles: Vec<_> = rows.iter().take(3).map(|row| row.title.as_str()).collect();
    assert_eq!(titles, ["Settings", "Windows", "Notes"]);
    assert_eq!(rows[1].detail, "3 apps");

    open.open_group("Windows");
    assert_eq!(open.titles(), ["Notepad", "Paint", "Noter"]);
    // What is typed there searches there.
    open.prompt.typed("no");
    assert_eq!(open.titles(), ["Notepad", "Noter"]);
    assert_eq!(open.prompt.box_search(), None);
    assert_eq!(open.press(Press::Enter)[0], launches("windows.notepad"));
}

#[test]
fn the_arrow_opens_a_group_and_nothing_else() {
    let mut open = Open::with_windows();
    open.press(Press::Open);
    assert!(open.prompt.inside().is_none());
    open.press(Press::Down);
    open.press(Press::Open);
    assert_eq!(open.prompt.inside().unwrap().name, "Windows");
    // Back picks the group again, and once more changes nothing.
    open.press(Press::Back);
    open.press(Press::Back);
    assert!(open.prompt.inside().is_none());
    assert_eq!(open.prompt.selected(), 1);
}

#[test]
fn the_typed_text_goes_along_when_it_narrows_the_group() {
    let mut open = Open::with_windows();
    open.prompt.typed("not");
    let revision = open.prompt.revision();
    open.open_group("Windows");
    assert_eq!(open.prompt.query(), "not");
    assert_eq!(open.titles(), ["Notepad", "Noter"]);
    assert_eq!(open.prompt.revision(), revision);
    open.press(Press::Back);

    // The group's own name matches all it has, so it is not kept.
    open.prompt.typed("windo");
    open.open_group("Windows");
    assert_eq!(open.titles().len(), 3);
    assert_eq!(open.prompt.query(), "");
    assert_ne!(open.prompt.revision(), revision);
    open.press(Press::Back);
    assert_eq!(open.prompt.query(), "windo");
}

#[test]
fn an_apps_actions_are_one_row_beside_it() {
    let mut open = Open::with_windows();
    open.prompt.typed("sett");
    let group = |row: &&Entry| row.group.is_some();
    let rows = open.rows();
    let actions = rows.iter().find(group).unwrap();
    assert_eq!(
        (actions.title.as_str(), actions.detail.as_str()),
        ("Settings", "3 actions")
    );
    open.open_group("Settings");
    assert_eq!(open.titles(), ["Appearance", "Network", "Power"]);
}

#[test]
fn what_was_meant_is_not_in_a_group() {
    let mut open = Open::with_windows();
    // One match needs no group, nor does one that is called what was typed.
    open.prompt.typed("pai");
    assert!(open.titles().contains(&"Paint".into()));
    open.prompt.typed("netw");
    assert!(open.titles().contains(&"Network".into()));
    open.prompt.typed("Noter");
    assert!(open.titles().contains(&"Noter".into()));

    // Letters scattered over an ID find less than a name does.
    open.prompt.typed("notep");
    assert!(open.titles().contains(&"Notepad".into()));

    // Nor one that was picked before.
    open.prompt.typed("");
    open.open_group("Windows");
    open.prompt.typed("paint");
    assert_eq!(open.press(Press::Enter)[0], launches("windows.paint"));
    for _ in 0..2 {
        open.shell.apply(Action::Palette { visible: None }).unwrap();
        open.prompt.follow(&open.shell);
    }
    let titles = open.titles();
    assert_eq!(titles[0], "Paint");
    assert!(titles.contains(&"Windows".into()));
}
