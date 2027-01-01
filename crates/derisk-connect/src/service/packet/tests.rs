use serde_json::json;

use super::{Kind, Packet};

impl Packet {
    /// The same packet with a file that is fetched from `port`.
    pub(crate) fn with_payload(mut self, port: u16, size: i64) -> Self {
        self.payload_size = Some(size);
        self.payload_transfer_info = Some(json!({ "port": port }));
        self
    }
}

#[test]
fn a_packet_is_one_line() {
    let packet = Packet::new(Kind::Pair, json!({ "pair": true, "timestamp": 7 }));
    let line = packet.line();
    let end = line.iter().position(|byte| *byte == b'\n');
    assert_eq!(end, Some(line.len() - 1));
    let read = Packet::read(&line).unwrap();
    assert_eq!(read.kind(), Some(Kind::Pair));
    assert!(read.says("pair"));
    assert_eq!(read.number("timestamp"), Some(7));
}

#[test]
fn what_other_versions_send_is_read() {
    let line = br#"{"id":"12","type":"kdeconnect.battery","body":{},"payloadSize":0,"payloadTransferInfo":{}}"#;
    let packet = Packet::read(line).unwrap();
    assert_eq!(packet.kind(), None);
    assert_eq!(packet.payload(), None);
    assert!(Packet::read(b"not a packet").is_err());
}

#[test]
fn a_file_says_where_it_is() {
    let share = Packet::new(Kind::Share, json!({ "filename": "a.txt" }));
    assert_eq!(share.payload(), None);
    let known = share.clone().with_payload(1739, 12);
    assert_eq!(known.payload(), Some((1739, Some(12))));
    assert_eq!(share.with_payload(1739, -1).payload(), Some((1739, None)));
}

#[test]
fn a_list_names_what_is_understood() {
    let body = json!({ "incomingCapabilities": ["kdeconnect.lock", "other"] });
    let identity = Packet::new(Kind::Identity, body);
    assert!(identity.lists("incomingCapabilities", Kind::Lock));
    assert!(!identity.lists("incomingCapabilities", Kind::Status));
    assert!(!identity.lists("outgoingCapabilities", Kind::Lock));
}
