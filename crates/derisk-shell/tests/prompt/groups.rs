//! Rows that open more rows under them.

use derisk_actions::action::Action;
use derisk_shell::{
    palette::{App, AppAction, Entry, Group, Owner, Place},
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

    /// The titles of the rows under the group that is open.
    fn within(&mut self) -> Vec<String> {
        let rows = self.rows().into_iter();
        let within = rows.filter(|row| row.place() == Place::Within);
        within.map(|row| row.title).collect()
    }

    /// The title of the picked row, and how it stands to the others.
    fn picked(&mut self) -> (String, Place) {
        let row = self.rows().swap_remove(self.prompt.selected());
        (row.title.clone(), row.place())
    }

    /// Opens the group called `name`.
    fn open_group(&mut self, name: &str) {
        let mut rows = self.rows().into_iter();
        let row = rows.find(|row| row.group.is_some() && row.title == name);
        let key = row.expect(name).key();
        assert_eq!(self.press(Press::Row(key)), []);
        assert_eq!(self.picked(), (name.to_owned(), Place::Open));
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
    assert_eq!(rows[1].detail, "3");

    assert_eq!(rows[1].place(), Place::Folded);

    open.open_group("Windows");
    let titles = open.titles();
    let all = ["Settings", "Windows", "Notepad", "Paint", "Noter", "Notes"];
    assert_eq!(titles[..6], all);
    // What is typed finds some of them, and everything else still.
    open.prompt.typed("no");
    assert_eq!(open.within(), ["Notepad", "Noter"]);
    assert!(open.titles().contains(&"Notes".into()));
    assert_eq!(open.prompt.box_search(), Some("no"));
}

#[test]
fn the_arrows_open_and_fold_a_group_and_nothing_else() {
    let mut open = Open::with_windows();
    let folded = open.titles();
    for arrow in [Press::Open, Press::Fold] {
        open.press(arrow);
        assert_eq!(open.titles(), folded);
    }
    open.press(Press::Down);
    open.press(Press::Open);
    assert_eq!(open.picked(), ("Windows".into(), Place::Open));
    // One that is open stays so.
    open.press(Press::Open);
    assert_eq!(open.within().len(), 3);

    // From one of its rows, its own is picked again.
    open.press(Press::Down);
    open.press(Press::Down);
    assert_eq!(open.picked(), ("Paint".into(), Place::Within));
    open.press(Press::Fold);
    assert_eq!(open.picked(), ("Windows".into(), Place::Folded));
    assert_eq!(open.titles(), folded);
}

#[test]
fn enter_opens_and_folds_a_group_and_runs_its_rows() {
    let mut open = Open::with_windows();
    open.press(Press::Down);
    for place in [Place::Open, Place::Folded, Place::Open] {
        assert_eq!(open.press(Press::Enter), []);
        assert_eq!(open.picked(), ("Windows".into(), place));
    }
    open.press(Press::Down);
    assert_eq!(open.press(Press::Enter)[0], launches("windows.notepad"));
}

#[test]
fn every_group_is_folded_when_the_palette_opens() {
    let mut open = Open::with_windows();
    open.open_group("Windows");
    for _ in 0..2 {
        open.shell.apply(Action::Palette { visible: None }).unwrap();
        open.prompt.follow(&open.shell);
    }
    assert_eq!(open.within(), Vec::<String>::new());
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
        ("Settings", "3")
    );
    open.open_group("Settings");
    assert_eq!(open.within(), ["Appearance", "Network", "Power"]);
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
