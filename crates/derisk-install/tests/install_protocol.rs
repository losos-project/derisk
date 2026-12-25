//! What the installer and its backend say to each other, line by line.

use derisk_install::install::{self, Disk, Event, Request};

#[test]
fn requests_are_one_line_each() {
    assert_eq!(
        install::request_line(&Request::Disks),
        "{\"method\":\"disks\"}\n"
    );
    assert_eq!(
        install::request_line(&Request::Install {
            disk: "/dev/vda".into(),
            more: Vec::new(),
            pin: None,
        }),
        "{\"method\":\"install\",\"disk\":\"/dev/vda\"}\n"
    );
    assert_eq!(
        install::request_line(&Request::Install {
            disk: "/dev/vda".into(),
            more: Vec::new(),
            pin: Some("246813".into()),
        }),
        "{\"method\":\"install\",\"disk\":\"/dev/vda\",\"pin\":\"246813\"}\n"
    );
    assert_eq!(
        install::request_line(&Request::Install {
            disk: "/dev/vda".into(),
            more: vec!["/dev/vdb".into(), "/dev/vdc".into()],
            pin: None,
        }),
        "{\"method\":\"install\",\"disk\":\"/dev/vda\",\"more\":[\"/dev/vdb\",\"/dev/vdc\"]}\n"
    );
    assert_eq!(
        install::request_line(&Request::TryLive),
        "{\"method\":\"try_live\"}\n"
    );
}

#[test]
fn a_hello_says_what_the_backend_can_do() {
    assert_eq!(
        install::parse_event(
            "{\"event\":\"hello\",\"name\":\"LosOS Desktop\",\"encryption\":true}"
        ),
        Some(Event::Hello {
            name: "LosOS Desktop".into(),
            source: None,
            release: None,
            report: None,
            encryption: true,
            live: false,
            several_disks: false,
        })
    );
    assert_eq!(
        install::parse_event("{\"event\":\"hello\",\"name\":\"LosOS Desktop\"}"),
        Some(Event::Hello {
            name: "LosOS Desktop".into(),
            source: None,
            release: None,
            report: None,
            encryption: false,
            live: false,
            several_disks: false,
        })
    );
    assert_eq!(
        install::parse_event(
            "{\"event\":\"hello\",\"name\":\"LosOS Desktop\",\"release\":\"/run/losos/release\"}"
        ),
        Some(Event::Hello {
            name: "LosOS Desktop".into(),
            source: None,
            release: Some("/run/losos/release".into()),
            report: None,
            encryption: false,
            live: false,
            several_disks: false,
        })
    );
    assert_eq!(
        install::parse_event(
            "{\"event\":\"hello\",\"name\":\"LosOS Desktop\",\"report\":\"losos-project/desktop\"}"
        ),
        Some(Event::Hello {
            name: "LosOS Desktop".into(),
            source: None,
            release: None,
            report: Some("losos-project/desktop".into()),
            encryption: false,
            live: false,
            several_disks: false,
        })
    );
    assert_eq!(
        install::parse_event("{\"event\":\"hello\",\"name\":\"LosOS Desktop\",\"live\":true}"),
        Some(Event::Hello {
            name: "LosOS Desktop".into(),
            source: None,
            release: None,
            report: None,
            encryption: false,
            live: true,
            several_disks: false,
        })
    );
    assert!(matches!(
        install::parse_event("{\"event\":\"hello\",\"name\":\"LosOS\",\"several_disks\":true}"),
        Some(Event::Hello {
            several_disks: true,
            ..
        })
    ));
}

#[test]
fn backend_protocol_round_trips() {
    assert_eq!(
        install::parse_event("{\"event\":\"recovery_key\",\"key\":\"fgbjnkrc-ccjhnveb\"}"),
        Some(Event::RecoveryKey {
            key: "fgbjnkrc-ccjhnveb".into()
        })
    );
    let disks = install::parse_event(
        "{\"event\":\"disks\",\"disks\":[{\"path\":\"/dev/vda\",\"name\":\"vda\",\"size\":21474836480}]}",
    );
    let Some(Event::Disks { disks }) = disks else {
        panic!("not disks: {disks:?}");
    };
    assert_eq!(
        disks,
        [Disk {
            path: "/dev/vda".into(),
            name: "vda".into(),
            model: String::new(),
            size: 21_474_836_480,
            removable: false,
            seq: 0,
        }]
    );
    assert_eq!(disks[0].title(), "vda");
    assert_eq!(disks[0].size_text(), "21.5 GB");
    assert_eq!(install::parse_event("not json"), None);
    assert_eq!(install::parse_event("{\"event\":\"unknown\"}"), None);
}
