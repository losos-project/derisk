//! The tools that the model gets, and which of them ask the person first.

use derisk_actions::{action::Action, systemd::SessionOp};
use derisk_geom::{geom::rect, snap::SnapZone};
use derisk_ipc::{
    ipc,
    model::{self, Tool},
};
use derisk_shell::shell::Shell;
use serde_json::{Value, json};

#[test]
fn tools_parse_what_small_models_send() {
    // A window ID as a string, and null for "the focused window".
    assert_eq!(
        Tool::parse("snap_window", &json!({"zone": "left", "window": "4"})),
        Ok(Tool::Act(Action::Snap {
            window: Some(4),
            zone: SnapZone::Left
        }))
    );
    assert_eq!(
        Tool::parse("focus_window", &json!({"window": 4, "extra": null})),
        Ok(Tool::Act(Action::Focus { window: 4 }))
    );
    // Never "the focused window": the model names the one it means.
    assert_eq!(
        Tool::parse("close_window", &json!({"window": null})),
        Err("close_window needs \"window\" as a number".into())
    );
    // A boolean setting sent as one.
    assert_eq!(
        Tool::parse(
            "change_setting",
            &json!({"key": "top_bar.autohide", "value": true})
        ),
        Ok(Tool::ChangeSetting {
            key: "top_bar.autohide".into(),
            value: "true".into()
        })
    );
    // The palette is where the person asked, but a destructive operation
    // is still confirmed on screen: the model runs as an agent.
    assert_eq!(
        Tool::parse("session", &json!({"op": "reboot"})),
        Ok(Tool::Act(Action::Session {
            op: SessionOp::Reboot,
            confirmed: true
        }))
    );
    assert!(Tool::parse("snap_window", &json!({"zone": "sideways"})).is_err());
    assert!(Tool::parse("open_app", &json!({})).is_err());
    assert_eq!(
        Tool::parse("rm_rf", &json!({})),
        Err("there is no tool called rm_rf".into())
    );
}

#[test]
fn every_listed_tool_parses_and_has_a_label() {
    let tools = model::tools();
    let samples = json!({
        "app": "files", "window": 4, "zone": "left", "workspace": 2, "layout": "tall",
        "visible": true, "url": "https://example.org", "query": "nixos", "path": "/tmp",
        "key": "desktop.gaps", "value": "8", "element": 3, "text": "hi", "keys": "ctrl+s",
        "op": "lock",
    });
    for tool in &tools {
        let name = tool.name;
        let args: serde_json::Map<String, Value> = tool.parameters["properties"]
            .as_object()
            .unwrap()
            .keys()
            .map(|k| (k.clone(), samples[k].clone()))
            .collect();
        let parsed = Tool::parse(name, &Value::Object(args));
        assert!(parsed.is_ok(), "{name}: {parsed:?}");
        assert!(!parsed.unwrap().label().is_empty(), "{name}");
    }
}

#[test]
fn clicks_typing_settings_files_and_session_operations_ask_first() {
    let asks = |name: &str, args: Value| Tool::parse(name, &args).unwrap().needs_approval();
    assert!(asks("click_element", json!({"element": 3})));
    assert!(asks("type_text", json!({"text": "hello"})));
    assert!(asks("press_keys", json!({"keys": "ctrl+s"})));
    assert!(asks(
        "change_setting",
        json!({"key": "appearance.scheme", "value": "light"})
    ));
    assert!(asks("open_file", json!({"path": "/home/me/notes.txt"})));
    assert!(asks("session", json!({"op": "lock"})));
    // Looking, opening apps and pages, and moving windows don't.
    assert!(!asks("get_desktop", json!({})));
    assert!(!asks("find_elements", json!({"name": "Save"})));
    assert!(!asks("open_app", json!({"app": "files"})));
    assert!(!asks("snap_window", json!({"zone": "right", "window": 2})));
    assert!(!asks("open_url", json!({"url": "https://example.org"})));
}

#[test]
fn live_tools_become_agent_requests() {
    assert_eq!(
        Tool::Click { element: 7 }.request(),
        Some(json!({"method": "act", "element": 7, "action": "click"}))
    );
    assert_eq!(
        Tool::PressKeys {
            keys: "ctrl+s".into()
        }
        .request(),
        Some(json!({"method": "input", "events": [{"type": "key", "key": "ctrl+s"}]}))
    );
    assert_eq!(Tool::GetDesktop.request(), None);
}

#[test]
fn the_desktop_reads_as_a_line_per_window() {
    let mut shell = Shell::new(rect(0, 0, 1920, 1080), false);
    let (files, _) = shell.map_window("org.derisk.files", "Home");
    shell.map_window("firefox", "News - Firefox");
    shell
        .apply(Action::MoveToWorkspace {
            window: Some(files.get()),
            workspace: 2,
        })
        .unwrap();
    let text = model::describe(&ipc::state(&shell), &shell.apps);
    assert!(text.starts_with("Workspace 1 (showing):\n"), "{text}");
    assert!(text.contains("\"News - Firefox\", focused\n"), "{text}");
    assert!(text.contains("Workspace 2:\n  window "), "{text}");
    assert!(text.contains("\"Home\"\n"), "{text}");
}
