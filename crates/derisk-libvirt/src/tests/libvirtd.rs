//! Against the libvirtd of the machine running the tests, so ignored.

use crate::{Connection, code};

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
