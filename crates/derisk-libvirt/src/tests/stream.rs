//! Daemons that say something other than the reply, or nothing.

use std::{
    io::{Read, Write},
    os::unix::net::UnixListener,
    thread,
};

use super::{auth_none, daemon};
use crate::{
    Connection, Error, SYSTEM_URI,
    protocol::{
        HEADER_LEN, NET_CALL, NET_REPLY, PROC_AUTH_LIST, PROC_CONNECT_OPEN, REMOTE_PROGRAM,
    },
    xdr::{Decoder, Encoder},
};

/// A daemon that sends a keepalive and an event before the reply, and then
/// a reply to a call nobody made.
#[test]
fn messages_that_are_not_the_reply_are_skipped() {
    let path = std::env::temp_dir().join(format!("derisk-libvirt-{}-noise", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let listener = UnixListener::bind(&path).unwrap();
    thread::spawn(move || {
        let (mut socket, _) = listener.accept().unwrap();
        let read = |socket: &mut std::os::unix::net::UnixStream| {
            let mut length = [0; 4];
            socket.read_exact(&mut length).unwrap();
            let mut packet = vec![0; u32::from_be_bytes(length) as usize - 4];
            socket.read_exact(&mut packet).unwrap();
            Decoder::new(&packet).fixed::<24>().unwrap()[16..20].to_vec()
        };
        let packet = |prog: u32, proc: i32, kind: u32, serial: u32, body: &[u8]| {
            let mut message = Encoder::default();
            message
                .u32((4 + HEADER_LEN + body.len()) as u32)
                .u32(prog)
                .u32(1)
                .i32(proc)
                .u32(kind)
                .u32(serial)
                .u32(0);
            let mut message = message.finish();
            message.extend_from_slice(body);
            message
        };
        // AUTH_LIST, then CONNECT_OPEN, each behind some noise.
        for (proc, body) in [
            (PROC_AUTH_LIST, vec![0, 0, 0, 0]),
            (PROC_CONNECT_OPEN, vec![]),
        ] {
            let serial = u32::from_be_bytes(read(&mut socket).try_into().unwrap());
            socket
                .write_all(&packet(0x6b65_6570, 1, NET_CALL, 99, &[]))
                .unwrap();
            socket
                .write_all(&packet(REMOTE_PROGRAM, 340, 2, 0, &[0, 0, 0, 1]))
                .unwrap();
            socket
                .write_all(&packet(REMOTE_PROGRAM, proc, NET_REPLY, serial + 100, &[]))
                .unwrap();
            socket
                .write_all(&packet(REMOTE_PROGRAM, proc, NET_REPLY, serial, &body))
                .unwrap();
        }
    });
    Connection::open_at(&path, SYSTEM_URI, true).unwrap();
}

#[test]
fn a_daemon_that_hangs_up_leaves_a_connection_that_fails() {
    let socket = daemon(
        "hangup",
        Box::new(|_, proc, _| auth_none(proc).unwrap_or(Err((1, "x")))),
    );
    let connection = Connection::open_at(&socket, SYSTEM_URI, true).unwrap();
    // The socket goes away under the connection, as it does when the daemon
    // is stopped.
    connection
        .stream
        .lock()
        .unwrap()
        .socket
        .shutdown(std::net::Shutdown::Both)
        .unwrap();
    assert!(matches!(connection.list_all_domains(), Err(Error::Io(_))));
    assert!(matches!(
        connection.list_all_domains(),
        Err(Error::Protocol(_))
    ));
}

#[test]
fn an_absurd_length_is_refused_before_it_is_allocated() {
    let path = std::env::temp_dir().join(format!("derisk-libvirt-{}-huge", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let listener = UnixListener::bind(&path).unwrap();
    thread::spawn(move || {
        let (mut socket, _) = listener.accept().unwrap();
        let mut sink = [0; 64];
        let _ = socket.read(&mut sink);
        socket.write_all(&u32::MAX.to_be_bytes()).unwrap();
        // Keep the socket open until the client has read the length.
        let _ = socket.read(&mut sink);
    });
    assert!(matches!(
        Connection::open_at(&path, SYSTEM_URI, true),
        Err(Error::Protocol(_))
    ));
}
