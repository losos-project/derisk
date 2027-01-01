//! What systemd-resolved says of a printer, and what becomes of it.

use super::*;

const BROWSED: &str = r#"{"browserServiceData":[{"updateFlag":"added","family":2,"name":"Office (2nd floor)","type":"_ipp._tcp","domain":"local","ifindex":3}]}
{"browserServiceData":[{"updateFlag":"added","family":10,"name":"Office (2nd floor)","type":"_ipp._tcp","domain":"local","ifindex":3},{"updateFlag":"added","family":2,"name":"Attic","type":"_ipp._tcp","domain":"local","ifindex":3}]}
{"browserServiceData":[{"updateFlag":"removed","family":2,"name":"Attic","type":"_ipp._tcp","domain":"local","ifindex":3}]}
"#;

fn resolved(host: &str, path: &str) -> String {
    json!({
        "services": [{"priority": 0, "weight": 0, "port": 8631, "hostname": host}],
        "txt": [format!("rp={path}"), "ty=LosOS Laser", "note=By the\u{7} stairs", "Duplex=T"],
    })
    .to_string()
}

#[test]
fn a_printer_is_named_once_and_only_while_it_is_there() {
    assert_eq!(Nearby::names(BROWSED), ["Office (2nd floor)"]);
    assert_eq!(Nearby::names("not json\n"), Vec::<String>::new());
}

#[test]
fn a_printer_has_its_name_place_and_address() {
    let found = Nearby::read(
        Scheme::Ipp,
        "Office (2nd floor)",
        &resolved("printer.local", "ipp/print"),
    );
    assert_eq!(
        found,
        Some(Nearby {
            name: "Office (2nd floor)".into(),
            place: "By the stairs".into(),
            addresses: vec!["ipp://printer.local:8631/ipp/print".into()],
        })
    );
}

#[test]
fn an_address_is_not_made_of_anything_else() {
    let read = |host, path| Nearby::read(Scheme::Ipps, "Office", &resolved(host, path));
    assert_eq!(read("printer.local/?a=", "ipp/print"), None);
    assert_eq!(read("printer.local", "ipp/print?waitjob=false"), None);
    assert_eq!(read("printer.local", "ipp/faxout"), None);
    assert_eq!(Nearby::read(Scheme::Ipp, "Office", ""), None);
}

#[test]
fn a_printer_reached_in_two_ways_is_listed_once() {
    let read = |scheme| Nearby::read(scheme, "Office", &resolved("printer.local", "ipp/print"));
    let mut all: Vec<Nearby> = read(Scheme::Ipps).into_iter().collect();
    Nearby::merge(&mut all, read(Scheme::Ipp).unwrap());
    assert_eq!(all.len(), 1);
    assert_eq!(
        all[0].addresses,
        [
            "ipps://printer.local:8631/ipp/print",
            "ipp://printer.local:8631/ipp/print"
        ]
    );
    let added = Printer {
        device: all[0].addresses[1].clone(),
        ..Printer::default()
    };
    assert!(all[0].is(&added));
}

#[test]
fn an_address_can_be_typed() {
    let addresses = |typed| Nearby::typed(typed).map(|found| found.addresses);
    assert_eq!(
        addresses(" 192.168.1.20 ").unwrap(),
        [
            "ipps://192.168.1.20/ipp/print",
            "ipp://192.168.1.20/ipp/print"
        ]
    );
    assert_eq!(
        addresses("ipp://printer.local:8631/printers/Office").unwrap(),
        ["ipp://printer.local:8631/printers/Office"]
    );
    for wrong in [
        "",
        "http://printer.local/",
        "two words",
        "file:///etc/passwd",
    ] {
        assert_eq!(addresses(wrong), None, "{wrong}");
    }
}
