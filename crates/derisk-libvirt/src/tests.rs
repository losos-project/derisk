//! Against a daemon of the tests' own, which speaks the protocol from the
//! other end, and (ignored, `cargo test -p derisk-libvirt -- --ignored`)
//! against the libvirtd of the machine running them.

use std::{
    io::{Read, Write},
    os::unix::net::UnixListener,
    path::PathBuf,
    thread,
};

use super::*;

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

fn domain() -> Domain {
    Domain {
        name: "work".into(),
        uuid: *b"0123456789abcdef",
        id: -1,
    }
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

#[test]
fn a_session() {
    let socket = daemon(
        "session",
        Box::new(|prog, proc, args| {
            if let Some(answer) = auth_none(proc) {
                if proc == PROC_CONNECT_OPEN {
                    assert_eq!(args.optional_string().unwrap().as_deref(), Some(SYSTEM_URI));
                    assert_eq!(args.u32().unwrap(), CONNECT_RO);
                }
                return answer;
            }
            let mut ret = Encoder::default();
            match (prog, proc) {
                (REMOTE_PROGRAM, PROC_CONNECT_LIST_ALL_DOMAINS) => {
                    assert_eq!((args.i32().unwrap(), args.u32().unwrap()), (1, 0));
                    ret.u32(2);
                    domain().encode(&mut ret);
                    Domain {
                        name: "näme".into(),
                        uuid: [7; 16],
                        id: 3,
                    }
                    .encode(&mut ret);
                    ret.u32(2);
                }
                (REMOTE_PROGRAM, PROC_DOMAIN_LOOKUP_BY_NAME) => {
                    assert_eq!(args.string().unwrap(), "work");
                    domain().encode(&mut ret);
                }
                (REMOTE_PROGRAM, PROC_DOMAIN_GET_STATE) => {
                    assert_eq!(Domain::decode(args).unwrap(), domain());
                    ret.i32(5).i32(1);
                }
                (REMOTE_PROGRAM, PROC_DOMAIN_GET_XML_DESC) => {
                    assert_eq!(Domain::decode(args).unwrap(), domain());
                    ret.string("<domain/>");
                }
                (REMOTE_PROGRAM, PROC_DOMAIN_IS_ACTIVE) => {
                    ret.i32(0);
                }
                (
                    REMOTE_PROGRAM,
                    PROC_DOMAIN_CREATE | PROC_DOMAIN_SHUTDOWN | PROC_DOMAIN_DESTROY,
                ) => {
                    assert_eq!(Domain::decode(args).unwrap(), domain());
                }
                (QEMU_PROGRAM, PROC_QEMU_DOMAIN_AGENT_COMMAND) => {
                    Domain::decode(args).unwrap();
                    assert_eq!(args.string().unwrap(), r#"{"execute":"guest-ping"}"#);
                    assert_eq!((args.i32().unwrap(), args.u32().unwrap()), (5, 0));
                    ret.optional_string(Some(r#"{"return":{}}"#));
                }
                other => panic!("a call nobody expected: {other:?}"),
            }
            Ok(ret.finish())
        }),
    );
    let connection = Connection::open_at(&socket, SYSTEM_URI, true).unwrap();

    let domains = connection.list_all_domains().unwrap();
    assert_eq!(domains.len(), 2);
    assert_eq!(domains[1].name, "näme");
    assert_eq!(domains[1].id, 3);
    assert_eq!(connection.lookup_domain_by_name("work").unwrap(), domain());
    assert_eq!(connection.domain_state(&domain()).unwrap(), (5, 1));
    assert_eq!(connection.domain_xml(&domain()).unwrap(), "<domain/>");
    assert!(!connection.domain_is_active(&domain()).unwrap());
    connection.domain_create(&domain()).unwrap();
    connection.domain_shutdown(&domain()).unwrap();
    connection.domain_destroy(&domain()).unwrap();
    assert_eq!(
        connection
            .qemu_agent_command(&domain(), r#"{"execute":"guest-ping"}"#, 5)
            .unwrap()
            .as_deref(),
        Some(r#"{"return":{}}"#)
    );
}

#[test]
fn libvirts_errors_come_with_their_number() {
    let socket = daemon(
        "error",
        Box::new(|_, proc, _| {
            auth_none(proc).unwrap_or(Err((
                code::NO_DOMAIN,
                "Domain not found: no domain with matching name 'nope'",
            )))
        }),
    );
    let connection = Connection::open_at(&socket, SYSTEM_URI, false).unwrap();
    let error = connection.lookup_domain_by_name("nope").unwrap_err();
    assert_eq!(error.code(), Some(code::NO_DOMAIN));
    assert_eq!(
        error.message(),
        "Domain not found: no domain with matching name 'nope'"
    );
    // An error is an answer: the connection is still good.
    assert!(connection.lookup_domain_by_name("nope").is_err());
    assert_eq!(
        connection
            .lookup_domain_by_name("nope")
            .unwrap_err()
            .to_string(),
        error.to_string()
    );
}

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

/// The daemon of the machine running the tests. libvirt's reply to a name
/// nobody has is the check that the whole path works, from the socket to the
/// error number; the rest lists whatever there is and reads it back.
#[test]
#[ignore = "needs libvirtd"]
fn against_libvirtd() {
    let connection = Connection::open(true).unwrap();
    for domain in connection.list_all_domains().unwrap() {
        let again = connection.lookup_domain_by_name(&domain.name).unwrap();
        assert_eq!(again.uuid, domain.uuid);
        let (state, _reason) = connection.domain_state(&again).unwrap();
        assert!(state <= 7);
        assert!(
            connection
                .domain_xml(&again)
                .unwrap()
                .starts_with("<domain")
        );
        assert_eq!(
            connection.domain_is_active(&again).unwrap(),
            state == 1 || state == 3
        );
    }
    let error = connection
        .lookup_domain_by_name("no-such-machine")
        .unwrap_err();
    assert_eq!(error.code(), Some(code::NO_DOMAIN));
}

/// Starts and stops the machine called by `DERISK_LIBVIRT_TEST_MACHINE`,
/// which must be defined and off, and which has no guest agent running.
#[test]
#[ignore = "needs libvirtd and a machine to start"]
fn drives_a_machine() {
    let name =
        std::env::var("DERISK_LIBVIRT_TEST_MACHINE").expect("name a defined, stopped machine");
    let connection = Connection::open(false).unwrap();
    let machine = connection.lookup_domain_by_name(&name).unwrap();
    assert!(!connection.domain_is_active(&machine).unwrap());

    connection.domain_create(&machine).unwrap();
    let machine = connection.lookup_domain_by_name(&name).unwrap();
    assert!(machine.id >= 0);
    assert!(connection.domain_is_active(&machine).unwrap());
    let (state, _) = connection.domain_state(&machine).unwrap();
    assert_eq!(state, 1);
    assert!(
        connection
            .domain_xml(&machine)
            .unwrap()
            .contains("<domain type='qemu' id=")
    );
    // Starting a running machine is libvirt's error, which derisk checks
    // for first.
    assert!(connection.domain_create(&machine).is_err());

    // Its agent never answers: libvirt says so with a number of its own.
    let error = connection
        .qemu_agent_command(&machine, r#"{"execute":"guest-ping"}"#, 1)
        .unwrap_err();
    assert!(
        matches!(
            error.code(),
            Some(code::AGENT_UNRESPONSIVE | code::OPERATION_INVALID)
        ),
        "{error:?}"
    );

    connection.domain_shutdown(&machine).unwrap();
    connection.domain_destroy(&machine).unwrap();
    assert!(!connection.domain_is_active(&machine).unwrap());
    let (state, _) = connection.domain_state(&machine).unwrap();
    assert_eq!(state, 5);
    // A stopped machine's agent is an invalid operation, not a timeout.
    let error = connection
        .qemu_agent_command(&machine, r#"{"execute":"guest-ping"}"#, 1)
        .unwrap_err();
    assert_eq!(error.code(), Some(code::OPERATION_INVALID), "{error:?}");
}
