use serde_json::json;

use super::{Seen, Service};

#[test]
fn phones_come_and_go() {
    let item = |flag: &str, name: &str| {
        json!({
            "updateFlag": flag, "family": 2, "name": name,
            "type": "_kdeconnect._udp", "domain": "local", "ifindex": 3,
        })
    };
    let unnamed = json!({ "updateFlag": "added", "family": 2 });
    let answer =
        json!({ "browserServiceData": [item("added", "one"), item("removed", "two"), unnamed] });
    let seen: Vec<Seen> = Seen::read(&answer).collect();
    let [Seen::Came(one), Seen::Went(two)] = seen.as_slice() else {
        panic!("{seen:?}");
    };
    assert_eq!(one.question()["name"], "one");
    assert_eq!(one.question()["ifindex"], 3);
    assert_ne!(one, two);
}

#[test]
fn a_phone_is_where_its_record_says() {
    let service = Service::read(&json!({
        "services": [{
            "port": 1716,
            "addresses": [
                { "family": 2, "address": [192, 168, 1, 7], "ifindex": 3 },
                { "family": 10, "address": [254, 128, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1], "ifindex": 3 },
                { "family": 10, "address": [1, 2] },
            ],
        }],
        "txt": ["id=abc", "name=My = phone", "type=phone", "protocol=8"],
    }))
    .unwrap();
    let addresses: Vec<String> = service
        .addresses()
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(addresses, ["192.168.1.7:1716", "[fe80::1%3]:1716"]);
    assert_eq!(service.word("name"), Some("My = phone"));
    assert_eq!(service.word("nothing"), None);
    assert!(service.handheld());
}

#[test]
fn a_record_without_a_service_is_no_phone() {
    assert_eq!(Service::read(&json!({ "services": [] })), None);
}
