//! Against a daemon of the tests' own, which speaks the protocol from the
//! other end, and (ignored, `cargo test -p derisk-libvirt -- --ignored`)
//! against the libvirtd of the machine running them.

mod connecting;
mod fake;
mod libvirtd;
mod stream;

pub(crate) use fake::{auth_none, daemon};

use super::*;
use crate::protocol::{
    PROC_CONNECT_LIST_ALL_DOMAINS, PROC_DOMAIN_CREATE, PROC_DOMAIN_DESTROY, PROC_DOMAIN_GET_STATE,
    PROC_DOMAIN_GET_XML_DESC, PROC_DOMAIN_IS_ACTIVE, PROC_DOMAIN_LOOKUP_BY_NAME,
    PROC_DOMAIN_SHUTDOWN, PROC_QEMU_DOMAIN_AGENT_COMMAND, QEMU_PROGRAM,
};

fn domain() -> Domain {
    Domain {
        name: "work".into(),
        uuid: *b"0123456789abcdef",
        id: -1,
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
