//! What ends the wait for the greeter's next request.

use std::io::Write;

use super::*;

/// The display manager's end of a greeter's connection, the greeter's end,
/// and a socket for Switch user at a path of its own.
fn sockets(name: &str) -> (UnixStream, UnixStream, UnixListener, std::path::PathBuf) {
    let path = std::env::temp_dir().join(format!("derisk-dm-{name}-{}", std::process::id()));
    let _ = fs::remove_file(&path);
    let switch = UnixListener::bind(&path).unwrap();
    let (ours, greeters) = UnixStream::pair().unwrap();
    (ours, greeters, switch, path)
}

#[test]
fn a_request_from_the_greeter_is_read() {
    let (ours, mut greeters, switch, path) = sockets("request");
    greeters.write_all(b"x").unwrap();
    assert!(readable(&ours, &switch));
    let _ = fs::remove_file(path);
}

#[test]
fn a_greeter_that_hung_up_is_read_to_its_end() {
    let (ours, greeters, switch, path) = sockets("hangup");
    drop(greeters);
    assert!(readable(&ours, &switch));
    let _ = fs::remove_file(path);
}

#[test]
fn switch_user_alone_is_not_a_request() {
    let (ours, _greeters, switch, path) = sockets("switch");
    let _asking = UnixStream::connect(&path).unwrap();
    assert!(!readable(&ours, &switch));
    let _ = fs::remove_file(path);
}
