//! An open app's menus in the row of its actions.

use derisk_actions::{
    action::Action,
    menu::{Menu, MenuEntry},
};
use derisk_shell::{
    palette::{App, AppAction, Entry, Place},
    prompt::{Press, Prompt},
};

use crate::Open;

impl Open {
    /// A palette over two open apps with a File menu each, of which the
    /// Editor has a desktop action too. Mail has the keyboard.
    fn with_menus() -> Self {
        let app = |name: &str, actions: Vec<AppAction>| App {
            id: format!("org.example.{name}"),
            name: name.into(),
            summary: String::new(),
            icon: "🖥".into(),
            keywords: String::new(),
            actions,
        };
        let new = AppAction {
            id: "new".into(),
            name: "New Window".into(),
        };
        let mut prompt = Prompt::default();
        prompt.apps = vec![
            app("Editor", vec![new]),
            app("Mail", Vec::new()),
            app("Notes", Vec::new()),
        ];
        Self::new(prompt, |shell| {
            for (app, item) in [("editor", "Save"), ("mail", "Send")] {
                let (window, _) = shell.map_window(app, app);
                let file = Menu {
                    title: "File".into(),
                    entries: vec![MenuEntry::item(item.to_lowercase(), item)],
                };
                shell.menus.register(window.get(), vec![file]);
            }
        })
    }

    fn window_of(&self, app: &str) -> u64 {
        let mut windows = self.shell.window_ids();
        let window = windows.find(|window| self.shell.window_label(*window).unwrap().0 == app);
        window.expect(app).get()
    }

    /// The titles of what the group called `name` lists.
    fn listed_in(&mut self, name: &str) -> Vec<String> {
        let mut rows = self.prompt.rows(&self.shell).into_iter();
        let row = rows.find(|row| row.group.is_some() && row.title == name);
        let key = row.expect(name).key();
        self.press(Press::Row(key));
        let rows = self.prompt.rows(&self.shell).into_iter();
        let within = rows.filter(|row| row.place() == Place::Within);
        within.map(|row| row.title).collect()
    }

    fn has(&mut self, title: &str) -> bool {
        let rows = self.prompt.rows(&self.shell);
        rows.iter().any(|row| row.title == title)
    }
}

#[test]
fn an_apps_row_has_what_the_top_bar_has_for_it() {
    let mut open = Open::with_menus();
    open.prompt.typed("editor");
    let titles = open.listed_in("Editor");
    let editor = open.window_of("editor");
    let mut expected = Vec::new();
    for menu in open.shell.menus.bar(Some(editor)) {
        collect(&menu.entries, &mut expected);
    }
    // Its desktop action comes after them.
    expected.push("New Window".to_owned());
    assert_eq!(titles, expected);

    // Under the app's row, its name and the item's are not said again.
    let rows = open.prompt.rows(&open.shell).into_iter();
    let under = rows.filter(|row| row.place() == Place::Within);
    let said = |row: Entry| row.detail_within("Editor").to_owned();
    let details: Vec<_> = under.map(said).collect();
    assert_eq!(
        details[titles.iter().position(|title| title == "Save").unwrap()],
        "File"
    );
    assert_eq!(details.last().unwrap(), "");

    // An item is found with the name of its app, and picked in its window.
    let save = Action::ActivateMenu {
        window: Some(editor),
        item: "save".into(),
    };
    let actions = open.enter("editor save");
    assert_eq!(actions[..2], [Action::Focus { window: editor }, save]);
}

#[test]
fn the_focused_apps_items_are_listed_once() {
    let mut open = Open::with_menus();
    open.prompt.typed("mail");
    let titles = open.listed_in("Mail");
    let sends = titles.iter().filter(|title| *title == "Send").count();
    assert_eq!(sends, 1);

    // Without the app's name it is the focused window's alone.
    let mut open = Open::with_menus();
    let sent = open.enter("send");
    assert!(matches!(sent[0], Action::ActivateMenu { .. }), "{sent:?}");
    open.prompt.typed("save");
    assert!(!open.has("Save"));
}

#[test]
fn an_app_that_is_not_open_has_no_menus() {
    let mut open = Open::with_menus();
    open.prompt.typed("notes");
    let rows = open.prompt.rows(&open.shell);
    assert!(rows.iter().any(|row| row.title == "Notes"));
    assert!(rows.iter().all(|row| row.group.is_none()), "{rows:?}");
}

fn collect(entries: &[MenuEntry], titles: &mut Vec<String>) {
    for entry in entries {
        match entry {
            MenuEntry::Item { label, .. } => titles.push(label.clone()),
            MenuEntry::Submenu { entries, .. } => collect(entries, titles),
            MenuEntry::Separator => {}
        }
    }
}
