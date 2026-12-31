//! Menus an app sends by itself, over Wayland or D-Bus.

use derisk::{geom::rect, ipc, shell::Shell};
use derisk_bar::Filled;

use super::menus::tabs;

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
    assert!(shell.menus.disown(7).is_empty(), "they are the app's now");
    shell.menus.register_app(w, Vec::new());
    assert!(!shell.menus.is_apps(w, "switch-0"));
    assert_eq!(shell.menus.app_menus(w), &[]);
}

#[test]
fn menus_on_the_bus_give_way_to_those_sent_to_derisk() {
    let mut shell = Shell::new(rect(0, 0, 1920, 1080), false);
    let (w, _) = shell.map_window("featherpad", "Untitled");
    let w = w.get();
    shell.menus.register_bus(w, tabs(&["a"]));
    assert!(shell.menus.is_on_bus(w));
    assert_eq!(shell.bar(None).filled, Filled::Opening);
    assert_eq!(shell.menus.recipient(w, "switch-0"), None);
    ipc::register_menu(&mut shell, 7, w, tabs(&["b"])).unwrap();
    assert!(!shell.menus.is_on_bus(w));
    assert_eq!(shell.bar(None).filled, Filled::Ahead);
    for menus in [tabs(&["a"]), Vec::new()] {
        shell.menus.register_bus(w, menus);
        assert_eq!(shell.menus.app_menus(w), tabs(&["b"]).as_slice());
    }
    shell.menus.unregister(w);
    shell.menus.register_bus(w, tabs(&["a"]));
    shell.menus.register_bus(w, Vec::new());
    assert!(!shell.menus.is_on_bus(w));
}
