//! Links to a phone that is another thread, over this computer's loopback.

use std::{
    fs,
    io::{Read, Write},
    net::{SocketAddr, TcpListener},
    path::PathBuf,
    thread::{self, JoinHandle},
    time::Duration,
};

use rustls::{ClientConnection, StreamOwned, pki_types::CertificateDer};
use serde_json::json;

use super::{Identity, Kind, Link, Packet, Tls};
use crate::service::{code::Code, file::Offer};

/// Names and folders for the tests.
struct Made(PathBuf);

impl Made {
    fn new(test: &str) -> Self {
        let folder = format!("derisk-connect-{test}-{}", std::process::id());
        let folder = std::env::temp_dir().join(folder);
        let _ = fs::remove_dir_all(&folder);
        for who in ["computer", "phone", "stranger"] {
            fs::create_dir_all(folder.join(who)).unwrap();
        }
        Self(folder)
    }

    fn identity(&self, who: &str) -> Identity {
        Identity::of(&self.0.join(who), who.to_owned(), true).unwrap()
    }
}

impl Drop for Made {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// The phone's end of a link.
type Ended = StreamOwned<ClientConnection, std::net::TcpStream>;

/// Reads one line, a byte at a time so that nothing after it is taken.
fn line(from: &mut impl Read) -> Packet {
    let mut line = Vec::new();
    while line.last() != Some(&b'\n') {
        let mut byte = [0];
        from.read_exact(&mut byte).unwrap();
        line.extend(byte);
    }
    Packet::read(&line).unwrap()
}

/// A phone that answers one call and then does `then`.
fn phone<Given: Send + 'static>(
    identity: Identity,
    computer: CertificateDer<'static>,
    then: impl FnOnce(Ended, Identity) -> Given + Send + 'static,
) -> (SocketAddr, JoinHandle<Given>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let answering = thread::spawn(move || {
        let (mut tcp, from) = listener.accept().unwrap();
        let hello = line(&mut tcp);
        assert_eq!(hello.kind(), Some(Kind::Identity));
        assert_eq!(hello.text("targetDeviceId"), Some(identity.id()));
        assert_ne!(
            hello.text("deviceName"),
            Some("computer"),
            "anyone reads it"
        );
        let tls = Tls::payload(&identity, computer, from.ip()).unwrap();
        let mut link = StreamOwned::new(tls, tcp);
        link.write_all(&identity.packet().line()).unwrap();
        then(link, identity)
    });
    (address, answering)
}

#[test]
fn packets_go_both_ways() {
    let made = Made::new("packets");
    let (computer, theirs) = (made.identity("computer"), made.identity("phone"));
    let (id, certificate) = (theirs.id().to_owned(), theirs.certificate());
    let (address, answering) = phone(theirs, computer.certificate(), |mut link, _| {
        let identity = line(&mut link);
        assert!(identity.lists("incomingCapabilities", Kind::LockRequest));
        // Two packets and something else at once, and a packet in two parts.
        let lock = Packet::new(Kind::LockRequest, json!({ "setLocked": true })).line();
        let all = [lock.as_slice(), b"nonsense\n", &lock, &lock[..9]].concat();
        link.write_all(&all).unwrap();
        link.write_all(&lock[9..]).unwrap();
        line(&mut link)
    });

    let (link, mut reader, identity) = Link::open(address, &computer, &id, None).unwrap();
    assert_eq!(identity.text("deviceName"), Some("phone"));
    assert_eq!(link.certificate(), &certificate);
    for _ in 0..3 {
        assert!(reader.packet().unwrap().unwrap().says("setLocked"));
    }
    link.wait(Duration::from_millis(1)).unwrap();
    assert!(Link::waited(&reader.packet().unwrap_err()));
    link.wait_forever().unwrap();
    link.send(&Packet::new(Kind::Lock, json!({ "isLocked": true })))
        .unwrap();
    assert!(answering.join().unwrap().says("isLocked"));
}

#[test]
fn a_paired_phone_has_to_show_its_certificate() {
    let made = Made::new("stranger");
    let (computer, theirs) = (made.identity("computer"), made.identity("phone"));
    let (id, expected) = (
        theirs.id().to_owned(),
        made.identity("stranger").certificate(),
    );
    let (address, _) = phone(theirs, computer.certificate(), |_, _| ());
    assert!(Link::open(address, &computer, &id, Some(expected)).is_err());
}

#[test]
fn a_phone_has_to_be_the_one_that_was_called() {
    let made = Made::new("other");
    let (computer, stranger) = (made.identity("computer"), made.identity("stranger"));
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let certificate = computer.certificate();
    let answering = thread::spawn(move || {
        let (mut tcp, from) = listener.accept().unwrap();
        line(&mut tcp);
        let tls = Tls::payload(&stranger, certificate, from.ip()).unwrap();
        let mut link = StreamOwned::new(tls, tcp);
        link.write_all(&stranger.packet().line()).unwrap();
        line(&mut link);
    });
    let id = made.identity("phone").id().to_owned();
    assert!(Link::open(address, &computer, &id, None).is_err());
    answering.join().unwrap();
}

#[test]
fn a_file_comes_over_a_connection_of_its_own() {
    let made = Made::new("file");
    let (computer, theirs) = (made.identity("computer"), made.identity("phone"));
    let (id, expected) = (theirs.id().to_owned(), computer.certificate());
    let (address, answering) = phone(theirs, expected, |mut link, identity| {
        let files = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = files.local_addr().unwrap().port();
        let share = Packet::new(Kind::Share, json!({ "filename": "note.txt" }));
        link.write_all(&share.with_payload(port, 5).line()).unwrap();
        let (tcp, _) = files.accept().unwrap();
        let tls = Tls::link(&identity, None).unwrap();
        StreamOwned::new(tls, tcp).write_all(b"hello").unwrap();
        link
    });
    let (link, mut reader, _) = Link::open(address, &computer, &id, None).unwrap();
    let offer = Offer::of(&reader.packet().unwrap().unwrap()).unwrap();
    let (from, certificate) = (link.address().unwrap(), link.certificate().clone());
    let folder = made.0.join("downloads");
    let name = offer.fetch(&computer, from, certificate, &folder).unwrap();
    assert_eq!(name, "note.txt");
    assert_eq!(fs::read(folder.join(name)).unwrap(), b"hello");
    drop((answering.join().unwrap(), link));
}

#[test]
fn both_ends_work_out_the_same_code() {
    let made = Made::new("code");
    let one = made.identity("computer").certificate();
    let other = made.identity("phone").certificate();
    let code = Code::of(&one, &other, 7).unwrap();
    assert_eq!(code, Code::of(&other, &one, 7).unwrap());
    assert_ne!(code, Code::of(&one, &other, 8).unwrap());
    assert_eq!(code.len(), 8);
    assert!(Code::of(&one, &CertificateDer::from(vec![1]), 7).is_err());
}

#[test]
fn an_identity_is_made_once() {
    let made = Made::new("identity");
    let (first, second) = (made.identity("computer"), made.identity("computer"));
    assert_eq!(first.id(), second.id());
    assert_eq!(first.certificate(), second.certificate());
    assert_ne!(first.id(), made.identity("phone").id());
}
