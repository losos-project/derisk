//! Apps' actions in the palette.

use derisk::{
    action::{Action, Effect},
    geom::rect,
    palette::{self, Category, History},
    shell::{Error, Shell},
};

use super::firefox;

#[test]
fn palette_lists_app_actions() {
    let mut shell = Shell::new(rect(0, 0, 1920, 1080), false);
    let extra = palette::desktop_app(&firefox(), "🖥");
    let entries = palette::entries(&shell, &[extra], &[]);

    let hits = palette::search(&entries, "private", &History::default());
    let private = &entries[hits[0]];
    assert_eq!(private.category, Category::AppAction);
    assert_eq!(private.title, "New Private Window");
    assert_eq!(private.detail, "Firefox");
    assert_eq!(
        private.actions,
        [Action::LaunchAction {
            app: "firefox.desktop".into(),
            id: "new-private-window".into()
        }]
    );

    // "firefox new window" finds the action through the app name.
    let hits = palette::search(&entries, "firefox new win", &History::default());
    assert_eq!(entries[hits[0]].title, "New Window");

    // Actions stay out of the empty list until picked once.
    let mut history = History::default();
    let empty = |h: &History| palette::search(&entries, "", h);
    assert!(
        empty(&history)
            .iter()
            .all(|&i| entries[i].category != Category::AppAction)
    );
    history.record(private);
    assert_eq!(entries[empty(&history)[0]].title, "New Private Window");

    let effects = shell.run(private.actions.clone()).into_result().unwrap();
    assert_eq!(
        effects,
        [Effect::LaunchAction {
            app: "firefox.desktop".into(),
            id: "new-private-window".into()
        }]
    );
    // Agents cannot smuggle commands through either field.
    let bad = |app: &str, id: &str| {
        Shell::new(rect(0, 0, 800, 600), false).apply(Action::LaunchAction {
            app: app.into(),
            id: id.into(),
        })
    };
    assert!(matches!(bad("rm -rf", "x"), Err(Error::NotLaunchable(_))));
    assert!(matches!(
        bad("firefox.desktop", "x; rm"),
        Err(Error::UnknownAction(_))
    ));
}
