use std::{fs::File, io::ErrorKind, net::UdpSocket, process::Command};

use super::Cell;

/// The filter holds the thread that loads it, so the other tests go on.
#[test]
fn nothing_outside_can_be_reached() {
    let tried = std::thread::spawn(|| {
        Cell::enter().unwrap();
        let held = vec![1_u8; 32 << 20];
        let file = File::open("/etc/passwd").map(drop);
        let network = UdpSocket::bind("127.0.0.1:0").map(drop);
        let program = Command::new("/bin/sh").spawn().map(drop);
        (held.len(), [file, network, program].map(Result::unwrap_err))
    });
    let (held, refused) = tried.join().unwrap();
    assert_eq!(held, 32 << 20);
    for error in refused {
        assert_eq!(error.kind(), ErrorKind::PermissionDenied);
    }
}
