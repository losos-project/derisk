//! The tests' own daemon.

use std::{
    io::{Read, Write},
    os::unix::net::UnixListener,
    path::PathBuf,
    thread,
};

use crate::{
    protocol::{
        AUTH_NONE, HEADER_LEN, NET_CALL, NET_REPLY, PROC_AUTH_LIST, PROC_CONNECT_OPEN,
        STATUS_ERROR, STATUS_OK,
    },
    xdr::{Decoder, Encoder},
};

/// What the fake daemon answers a call with: a body, or libvirt's error.
pub(crate) type Answer = std::result::Result<Vec<u8>, (i32, &'static str)>;
pub(crate) type Handler = Box<dyn FnMut(u32, i32, &mut Decoder) -> Answer + Send>;

/// Serves one connection on a socket of its own with `handler`, until the
/// client hangs up. Returns the socket's path.
pub(crate) fn daemon(name: &str, mut handler: Handler) -> PathBuf {
    let path = std::env::temp_dir().join(format!("derisk-libvirt-{}-{name}", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let listener = UnixListener::bind(&path).unwrap();
    thread::spawn(move || {
        let (mut socket, _) = listener.accept().unwrap();
        loop {
            let mut length = [0; 4];
            if socket.read_exact(&mut length).is_err() {
                return;
            }
            let mut packet = vec![0; u32::from_be_bytes(length) as usize - 4];
            socket.read_exact(&mut packet).unwrap();
            let mut call = Decoder::new(&packet);
            let (prog, vers, proc, kind, serial, status) = (
                call.u32().unwrap(),
                call.u32().unwrap(),
                call.i32().unwrap(),
                call.u32().unwrap(),
                call.u32().unwrap(),
                call.u32().unwrap(),
            );
            assert_eq!((vers, kind, status), (1, NET_CALL, STATUS_OK));
            let (status, body) = match handler(prog, proc, &mut call) {
                Ok(body) => (STATUS_OK, body),
                Err((code, message)) => {
                    let mut error = Encoder::default();
                    // code, domain (VIR_FROM_REMOTE), message, level, then
                    // dom, str1-3, int1-2 and net, which are absent or zero.
                    error
                        .i32(code)
                        .i32(13)
                        .optional_string(Some(message))
                        .i32(2)
                        .u32(0)
                        .u32(0)
                        .u32(0)
                        .u32(0)
                        .i32(0)
                        .i32(0)
                        .u32(0);
                    (STATUS_ERROR, error.finish())
                }
            };
            let mut reply = Encoder::default();
            reply
                .u32(u32::try_from(4 + HEADER_LEN + body.len()).unwrap())
                .u32(prog)
                .u32(vers)
                .i32(proc)
                .u32(NET_REPLY)
                .u32(serial)
                .u32(status);
            let mut reply = reply.finish();
            reply.extend_from_slice(&body);
            socket.write_all(&reply).unwrap();
        }
    });
    path
}

pub(crate) fn auth_none(proc: i32) -> Option<Answer> {
    match proc {
        PROC_AUTH_LIST => {
            let mut types = Encoder::default();
            types.u32(1).u32(AUTH_NONE);
            Some(Ok(types.finish()))
        }
        PROC_CONNECT_OPEN => Some(Ok(Vec::new())),
        _ => None,
    }
}
