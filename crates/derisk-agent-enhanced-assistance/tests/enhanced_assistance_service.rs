//! The process derisk runs, against a session that only says so much.

use std::{
    io::{BufRead as _, BufReader, Write as _},
    os::unix::net::UnixListener,
    thread,
};

use derisk_agent_enhanced_assistance::Service;
use serde_json::{Value, json};

#[test]
fn it_subscribes_first_and_ends_when_enhanced_assistance_is_stopped() {
    let dir = tempfile::tempdir().unwrap();
    let socket = dir.path().join("agent.sock");
    let listener = UnixListener::bind(&socket).unwrap();
    let agent = thread::spawn(move || Service::run(Some(socket)));

    let (mut stream, _) = listener.accept().unwrap();
    let mut requests = BufReader::new(stream.try_clone().unwrap()).lines();
    let first: Value = serde_json::from_str(&requests.next().unwrap().unwrap()).unwrap();
    assert_eq!(first, json!({"method": "enhanced_assistance_subscribe"}));
    for line in [
        json!({"ok": true, "result": {"mode": "guide", "asked": null}}),
        json!({"event": "enhanced_assistance_mode_changed", "mode": "act"}),
        json!({"event": "enhanced_assistance_stopped", "reason": "double_esc"}),
    ] {
        writeln!(stream, "{line}").unwrap();
    }
    assert_eq!(agent.join().unwrap(), Ok(()));
    assert!(requests.next().is_none(), "it asks for nothing after Stop");
}
