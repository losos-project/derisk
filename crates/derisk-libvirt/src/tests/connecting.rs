//! Reaching the daemon and what it wants before it answers.

use super::daemon;
use crate::{
    Connection, Error, SYSTEM_URI,
    protocol::{AUTH_POLKIT, PROC_AUTH_LIST, PROC_AUTH_POLKIT, PROC_CONNECT_OPEN},
    xdr::Encoder,
};

#[test]
fn polkit_is_asked_when_the_daemon_wants_it() {
    let mut asked = false;
    let socket = daemon(
        "polkit",
        Box::new(move |_, proc, _| match proc {
            PROC_AUTH_LIST => {
                let mut types = Encoder::default();
                types.u32(1).u32(AUTH_POLKIT);
                Ok(types.finish())
            }
            PROC_AUTH_POLKIT => {
                asked = true;
                let mut ret = Encoder::default();
                ret.i32(1);
                Ok(ret.finish())
            }
            PROC_CONNECT_OPEN => {
                assert!(asked, "opened before polkit was asked");
                Ok(Vec::new())
            }
            _ => unreachable!(),
        }),
    );
    Connection::open_at(&socket, SYSTEM_URI, false).unwrap();
}

#[test]
fn authentication_this_cannot_give_is_refused() {
    let socket = daemon(
        "sasl",
        Box::new(|_, proc, _| {
            assert_eq!(proc, PROC_AUTH_LIST);
            let mut types = Encoder::default();
            types.u32(1).u32(1);
            Ok(types.finish())
        }),
    );
    assert!(matches!(
        Connection::open_at(&socket, SYSTEM_URI, false),
        Err(Error::Auth(_))
    ));
}

#[test]
fn no_daemon_is_an_io_error() {
    let missing = std::env::temp_dir().join("derisk-libvirt-no-such-socket");
    assert!(matches!(
        Connection::open_at(&missing, SYSTEM_URI, true),
        Err(Error::Io(_))
    ));
}
