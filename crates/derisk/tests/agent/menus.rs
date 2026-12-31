//! Apps' menus: who registers them and who hears of a pick.

use derisk::{
    action::{Action, Effect},
    geom::rect,
    ipc,
    mcsapi::WindowId,
    menu::{Menu, MenuEntry},
    shell::Shell,
};
use serde_json::{Value, json};

#[test]
fn ipc_menus_feed_the_global_menu() {
    let mut shell = Shell::new(rect(0, 0, 1920, 1080), false);
    let (w, _) = shell.map_window("app", "App");
    let req = json!({
        "method": "register_menu",
        "window": w.get(),
        "menus": [{"title": "File", "entries": [{"kind": "item", "id": "open", "label": "Open"}]}],
    });
    let (resp, _) = ipc::handle_line(&mut shell, &req.to_string());
    assert_eq!(
        serde_json::from_str::<Value>(&resp).unwrap()["ok"],
        true,
        "{resp}"
    );
    let bar: Vec<_> = shell.menus.bar(Some(w.get())).collect();
    assert_eq!(bar[0].title, "File");
    assert_eq!(bar.last().unwrap().title, "Window");
}

#[test]
fn an_apps_window_menu_takes_the_shells_entries() {
    let mut shell = Shell::new(rect(0, 0, 1920, 1080), false);
    let (w, _) = shell.map_window("macos.com.apple.Calculator", "Calculator");
    shell.menus.register(
        w.get(),
        vec![
            Menu {
                title: "Calculator".into(),
                entries: vec![MenuEntry::item("1.0", "About Calculator")],
            },
            Menu {
                title: "Window".into(),
                entries: vec![MenuEntry::item("4.0", "Zoom")],
            },
            Menu {
                title: "Help".into(),
                entries: vec![],
            },
        ],
    );
    let bar: Vec<_> = shell.menus.bar(Some(w.get())).collect();
    let titles: Vec<_> = bar.iter().map(|m| m.title.as_str()).collect();
    assert_eq!(titles, ["Calculator", "Window", "Help"]);
    let window = &bar[1].entries;
    assert_eq!(window[0], MenuEntry::item("4.0", "Zoom"));
    assert_eq!(window[1], MenuEntry::Separator);
    assert!(window.contains(&MenuEntry::item("derisk.float", "Float").with_shortcut("Super+F")));

    // The first menu is named after the app, and the title shows it.
    assert!(derisk::menu::named_after(
        &bar,
        &["Calculator", "Calculator"]
    ));
    assert!(!derisk::menu::named_after(&bar[1..], &["Calculator"]));
    assert!(!derisk::menu::named_after(&bar, &["TextEdit", "Untitled"]));
}

fn tabs(titles: &[&str]) -> Vec<Menu> {
    vec![Menu {
        title: "Tabs".into(),
        entries: titles
            .iter()
            .enumerate()
            .map(|(i, t)| MenuEntry::item(format!("switch-{i}"), format!("Switch to {t}")))
            .chain([MenuEntry::Separator, MenuEntry::item("new-tab", "New Tab")])
            .collect(),
    }]
}

#[test]
fn live_menus_belong_to_the_connection_that_registered_them() {
    let mut shell = Shell::new(rect(0, 0, 1920, 1080), false);
    let (w, _) = shell.map_window("uranium", "Uranium");
    let (other, _) = shell.map_window("foot", "~");
    let (w, other) = (w.get(), other.get());

    assert_eq!(
        ipc::register_menu(&mut shell, 7, 999, tabs(&["a"])),
        Err("unknown window: 999".into())
    );
    assert_eq!(shell.menus.app_menus(999), &[]);

    assert_eq!(
        ipc::register_menu(&mut shell, 7, w, tabs(&["a"])),
        Ok(Value::Null)
    );
    assert_eq!(shell.menus.owner(w), Some(7));
    assert_eq!(
        ipc::register_menu(&mut shell, 8, w, tabs(&["b"])),
        Err(format!("another connection registered window {w}'s menus"))
    );
    assert_eq!(shell.menus.app_menus(w), tabs(&["a"]).as_slice());

    // The owner replaces its menus as tabs come and go.
    ipc::register_menu(&mut shell, 7, w, tabs(&["a", "b"])).unwrap();
    assert_eq!(shell.menus.app_menus(w), tabs(&["a", "b"]).as_slice());
    ipc::register_menu(&mut shell, 7, other, tabs(&["c"])).unwrap();

    // Picks go to the owner only for items it listed, never shell items.
    assert_eq!(shell.menus.recipient(w, "switch-1"), Some(7));
    assert_eq!(shell.menus.recipient(w, "new-tab"), Some(7));
    assert_eq!(shell.menus.recipient(w, "switch-9"), None);
    assert_eq!(shell.menus.recipient(w, "derisk.close"), None);

    // Its connection closing takes all its menus away.
    let mut gone = shell.menus.disown(7);
    gone.sort_unstable();
    assert_eq!(gone, vec![w, other]);
    assert_eq!(shell.menus.app_menus(w), &[]);
    assert_eq!(shell.menus.owner(w), None);
    ipc::register_menu(&mut shell, 8, w, tabs(&["b"])).unwrap();
    assert_eq!(shell.menus.owner(w), Some(8));
}

#[test]
fn unowned_menus_have_nobody_to_tell() {
    let mut shell = Shell::new(rect(0, 0, 1920, 1080), false);
    let (w, _) = shell.map_window("uranium", "Uranium");
    let w = w.get();
    ipc::register_menu(&mut shell, 7, w, tabs(&["a"])).unwrap();
    // The request without a live connection, as `derisk agent` handles it,
    // registers menus nobody owns.
    let req = json!({"method": "register_menu", "window": w, "menus": tabs(&["b"])});
    ipc::handle_line(&mut shell, &req.to_string());
    assert_eq!(shell.menus.owner(w), None);
    assert_eq!(shell.menus.recipient(w, "switch-0"), None);

    ipc::register_menu(&mut shell, 7, w, tabs(&["a"])).unwrap();
    shell.unmap_window(WindowId::new(w).unwrap()).unwrap();
    assert_eq!(shell.menus.owner(w), None);
}

#[test]
fn an_apps_own_menus_are_told_apart_and_go_with_it() {
    let mut shell = Shell::new(rect(0, 0, 1920, 1080), false);
    let (w, _) = shell.map_window("org.derisk.files", "Files");
    let w = w.get();
    ipc::register_menu(&mut shell, 7, w, tabs(&["a"])).unwrap();
    shell.menus.register_app(w, tabs(&["b"]));
    assert!(shell.menus.is_apps(w, "switch-0"));
    assert!(!shell.menus.is_apps(w, "switch-9"));
    assert!(!shell.menus.is_apps(w, "derisk.close"));
    assert_eq!(shell.menus.recipient(w, "switch-0"), None);
    assert_eq!(shell.menus.disown(7), [], "they are the app's now");
    shell.menus.register_app(w, Vec::new());
    assert!(!shell.menus.is_apps(w, "switch-0"));
    assert_eq!(shell.menus.app_menus(w), &[]);
}

#[test]
fn menu_picks_become_one_event_line() {
    let mut shell = Shell::new(rect(0, 0, 1920, 1080), false);
    let (w, _) = shell.map_window("uranium", "Uranium");
    let w = w.get();
    ipc::register_menu(&mut shell, 7, w, tabs(&["a"])).unwrap();
    let effects = shell
        .run([Action::ActivateMenu {
            window: Some(w),
            item: "switch-0".into(),
        }])
        .into_result()
        .unwrap();
    let [Effect::MenuActivated { window, item }] = effects.as_slice() else {
        panic!("{effects:?}");
    };
    assert_eq!(shell.menus.recipient(*window, item), Some(7));
    let line = ipc::menu_event(*window, item).to_string();
    assert!(!line.contains('\n'));
    assert_eq!(
        serde_json::from_str::<Value>(&line).unwrap(),
        json!({"event": "menu", "window": w, "item": "switch-0"})
    );
}
