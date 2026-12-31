//! The groups of the desktop's own rows, and those of virtual machines.

use derisk_shell::{
    palette::{App, Part},
    prompt::{Press, Prompt},
    shell::Shell,
};
use serde_json::json;

use crate::Open;

impl Open {
    /// A palette over five apps of the desktop's and one other.
    fn with_system_apps() -> Self {
        let app = |name: &str| App {
            id: name.to_lowercase(),
            name: name.into(),
            summary: String::new(),
            icon: "🖥".into(),
            keywords: String::new(),
            actions: Vec::new(),
        };
        let own = ["Files", "Settings", "Store", "Terminal", "Editor"];
        let mut prompt = Prompt::default();
        prompt.apps = own.map(app).into();
        prompt.apps.push(app("Firefox"));
        let own = own.map(|name| (name.to_lowercase(), Part::Apps.group()));
        prompt.groups = own.into_iter().collect();
        Self::new(prompt, |_| {})
    }

    /// The title and the detail of each row that opens a group.
    fn groups(&mut self) -> Vec<(String, String)> {
        let rows = self.prompt.rows(&self.shell).into_iter();
        let groups = rows.filter(|row| row.group.is_some());
        groups.map(|row| (row.title, row.detail)).collect()
    }

    fn lists(&mut self, title: &str) -> bool {
        let mut rows = self.prompt.rows(&self.shell).into_iter();
        rows.any(|row| row.group.is_none() && row.title == title)
    }
}

#[test]
fn the_desktops_apps_and_actions_are_a_row_each() {
    let mut open = Open::with_system_apps();
    let groups = open.groups();
    assert_eq!(groups[0], ("System apps".into(), "5 apps".into()));
    assert_eq!(groups[1].0, "System actions");
    assert_eq!(groups.len(), 2);
    assert!(open.lists("Firefox"));
    assert!(!open.lists("Files") && !open.lists("Lock Screen"));

    // The beginning of one name alone finds the app itself.
    open.prompt.typed("set");
    let first = &open.prompt.rows(&open.shell)[0];
    assert_eq!(first.title, "Settings");
}

#[test]
fn a_few_actions_and_those_after_the_scope_are_listed() {
    let mut open = Open::empty();
    open.prompt.typed("lock scr");
    assert!(open.lists("Lock Screen"));
    open.prompt.typed(">");
    assert_eq!(open.groups(), []);
}

#[test]
fn what_the_window_does_is_apart_from_what_the_desktop_does() {
    let mut open = Open::new(Prompt::default(), |shell: &mut Shell| {
        shell.map_window("foot", "sh");
    });
    let names: Vec<_> = open.groups().into_iter().map(|(name, _)| name).collect();
    assert!(names.contains(&"Window".into()) && names.contains(&"System actions".into()));
}

#[test]
fn a_machine_is_one_row_with_its_apps() {
    let machines = json!({"show": true, "machines": [
        {"name": "work", "label": "blue", "running": true, "screen": true, "service": false,
         "apps": [{"id": "foot", "name": "Foot"}, {"id": "gimp", "name": "GIMP"}]},
        {"name": "web", "label": "red", "running": false, "screen": false, "service": false,
         "apps": []},
    ]});
    let mut prompt = Prompt::default();
    prompt.groups.set_machines(["work", "web"].into_iter());
    let mut open = Open::new(prompt, |shell| {
        let sources = &mut shell.palette_sources;
        sources
            .register("machines".into(), machines, Some(u64::MAX))
            .unwrap();
    });
    assert!(open.groups().contains(&("work".into(), "2 apps".into())));
    // All that `web` has is the one row that starts it.
    assert!(open.lists("Start web"));

    let rows = open.prompt.rows(&open.shell);
    let work = rows.iter().find(|row| row.title == "work").unwrap();
    assert_eq!(open.press(Press::Row(work.key())), []);
    let titles = open
        .prompt
        .rows(&open.shell)
        .into_iter()
        .map(|row| row.title);
    let titles: Vec<_> = titles.collect();
    assert!(titles.contains(&"Foot in work".into()), "{titles:?}");
    assert!(titles.contains(&"Shut down work".into()), "{titles:?}");
}
