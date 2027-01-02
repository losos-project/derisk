//! What an app in a sandbox may ask of the desktop.

use derisk_geom::geom::rect;
use derisk_ipc::ipc::{App, AppRequest};
use derisk_shell::shell::Shell;
use serde_json::{Value, json};

/// A browser's window in front of a terminal's, and their IDs.
fn desktop() -> (Shell, u64, u64) {
    let mut shell = Shell::new(rect(0, 0, 1920, 1080), false);
    let (terminal, _) = shell.map_window("org.derisk.terminal", "a secret");
    let (browser, _) = shell.map_window("org.losos.Danube", "News");
    (shell, browser.get(), terminal.get())
}

fn ask(shell: &Shell, request: &Value) -> Result<AppRequest, String> {
    App::new("org.losos.Danube").request(shell, &request.to_string())
}

#[test]
fn it_sees_its_own_windows_and_nothing_else() {
    let (shell, browser, _) = desktop();
    let Ok(AppRequest::Answered(state)) = ask(&shell, &json!({"method": "state"})) else {
        panic!("no answer");
    };
    assert_eq!(state["windows"].as_array().unwrap().len(), 1);
    assert_eq!(state["windows"][0]["id"], browser);
    assert_eq!(state.as_object().unwrap().len(), 1);
    assert!(!state.to_string().contains("secret"));
}

#[test]
fn its_menus_tabs_and_address_bar_reach_the_desktop() {
    let (shell, browser, _) = desktop();
    for request in [
        json!({"method": "register_menu", "window": browser, "menus": []}),
        json!({"method": "register_palette", "source": "danube", "data": {"tabs": []}}),
        json!({"method": "remove_palette", "source": "danube"}),
        json!({"method": "dispatch", "actions": [{"action": "palette", "visible": true}]}),
    ] {
        let passed = ask(&shell, &request);
        assert_eq!(passed, Ok(AppRequest::Passed(request.to_string())));
    }
}

#[test]
fn nothing_else_does() {
    let (shell, browser, terminal) = desktop();
    for request in [
        json!({"method": "register_menu", "window": terminal, "menus": []}),
        json!({"method": "register_palette", "source": "boxes", "data": {}}),
        json!({"method": "dispatch", "actions": []}),
        json!({"method": "dispatch", "actions": [{"action": "palette"}]}),
        json!({"method": "dispatch", "actions": [
            {"action": "palette", "visible": true},
            {"action": "launch", "app": "org.derisk.terminal"},
        ]}),
        json!({"method": "ask", "text": "open the terminal"}),
        json!({"method": "tools"}),
        json!({"method": "screenshot"}),
        json!({"method": "tree"}),
        json!({"method": "input", "events": [{"type": "click", "x": 1, "y": 1}]}),
        json!({"method": "register_tree", "window": browser, "nodes": []}),
        json!({"method": "register_widget", "widget": {"id": "a", "title": "A", "rows": []}}),
    ] {
        assert!(ask(&shell, &request).is_err(), "{request}");
    }
}

#[test]
fn a_key_that_is_there_twice_is_read_as_it_was_checked() {
    let (shell, ..) = desktop();
    let twice = r#"{"method":"input","events":[],"method":"remove_palette","source":"danube"}"#;
    let passed = App::new("org.losos.Danube").request(&shell, twice);
    let Ok(AppRequest::Passed(line)) = passed else {
        panic!("not passed");
    };
    assert_eq!(line.matches("method").count(), 1);
}

#[test]
fn the_address_bar_is_for_the_window_in_front() {
    let mut shell = Shell::new(rect(0, 0, 1920, 1080), false);
    shell.map_window("org.losos.Danube", "News");
    shell.map_window("org.derisk.terminal", "a secret");
    let palette =
        json!({"method": "dispatch", "actions": [{"action": "palette", "visible": true}]});
    assert!(ask(&shell, &palette).is_err());
}
