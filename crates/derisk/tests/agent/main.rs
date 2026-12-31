//! The agent protocol: its lines, its binary and its socket.

mod app_menus;
mod menus;
mod requests;
mod steps;
mod widgets;

use std::{
    io::Write,
    process::{Command, Stdio},
};

use derisk::{action::Effect, geom::rect, ipc, shell::Shell};
use serde_json::Value;

#[test]
fn ipc_dispatch_state_and_tools() {
    let mut shell = Shell::new(rect(0, 0, 1920, 1080), false);
    let (resp, effects) = ipc::handle_line(
        &mut shell,
        r#"{"method":"dispatch","actions":[{"action":"launch","app":"foot"}]}"#,
    );
    assert_eq!(effects, vec![Effect::Launch { app: "foot".into() }]);
    assert_eq!(serde_json::from_str::<Value>(&resp).unwrap()["ok"], true);

    shell.map_window("foot", "foot");
    let (resp, _) = ipc::handle_line(&mut shell, r#"{"method":"state"}"#);
    let v: Value = serde_json::from_str(&resp).unwrap();
    assert_eq!(v["result"]["windows"][0]["app_id"], "foot");
    assert_eq!(v["result"]["form_factor"], "desktop");

    let (resp, _) = ipc::handle_line(&mut shell, r#"{"method":"tools"}"#);
    let v: Value = serde_json::from_str(&resp).unwrap();
    let names: Vec<_> = v["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap().to_owned())
        .collect();
    assert!(names.contains(&"dispatch".to_owned()));

    let (resp, effects) = ipc::handle_line(&mut shell, "{nope");
    assert_eq!(effects.len(), 0);
    assert_eq!(serde_json::from_str::<Value>(&resp).unwrap()["ok"], false);
}

#[test]
fn agent_binary_speaks_json_lines_on_stdio() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_derisk"))
        .arg("agent")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"{\"method\":\"ask\",\"text\":\"open kitty and snap it right\"}\n{\"method\":\"state\"}\n")
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    let lines: Vec<Value> = String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(lines.len(), 2);
    let window = &lines[1]["result"]["windows"][0];
    assert_eq!(window["app_id"], "kitty");
    assert_eq!(window["zone"], "right");
}

#[test]
fn socket_requests_are_capped() {
    use std::io::Cursor;

    let mut ok = Cursor::new(b"{\"method\":\"state\"}\nlast".to_vec());
    assert_eq!(
        derisk::ipc::read_request(&mut ok).unwrap().as_deref(),
        Some("{\"method\":\"state\"}")
    );
    assert_eq!(
        derisk::ipc::read_request(&mut ok).unwrap().as_deref(),
        Some("last")
    );
    assert_eq!(derisk::ipc::read_request(&mut ok).unwrap(), None);

    // A client that never sends a newline is cut off, not buffered forever.
    let limit = usize::try_from(derisk::ipc::MAX_REQUEST).unwrap();
    let endless = vec![b'a'; limit + 10];
    assert!(derisk::ipc::read_request(&mut Cursor::new(endless)).is_err());
}

#[test]
fn socket_dirs_others_could_swap_are_refused() {
    use std::{fs, os::unix::fs::PermissionsExt};
    let root = std::env::temp_dir().join(format!("derisk-sockdir-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let dir = |path: &str, mode: u32| {
        let path = root.join(path);
        fs::create_dir_all(&path).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(mode)).unwrap();
        path
    };
    dir("", 0o700);

    assert!(ipc::check_socket_dir(&dir("private", 0o700)).is_ok());
    assert!(ipc::check_socket_dir(&dir("open", 0o777)).is_err());
    // The check must not follow a link it cannot trust to stay put.
    std::os::unix::fs::symlink(root.join("private"), root.join("link")).unwrap();
    assert!(ipc::check_socket_dir(&root.join("link")).is_err());
    // Another user could rename `shared/private` away and put theirs there.
    dir("shared", 0o777);
    assert!(ipc::check_socket_dir(&dir("shared/private", 0o700)).is_err());
    // A sticky directory, like /tmp, does not let them.
    dir("sticky", 0o1777);
    assert!(ipc::check_socket_dir(&dir("sticky/private", 0o700)).is_ok());

    fs::set_permissions(root.join("shared"), fs::Permissions::from_mode(0o700)).unwrap();
    fs::remove_dir_all(&root).unwrap();
}
