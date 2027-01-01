//! The calendars a person added, on disk.

use std::{fs, os::unix::fs::PermissionsExt as _, path::PathBuf};

use derisk_calendar::{Problem, Shelf, Source};

const WORK: &str = "BEGIN:VCALENDAR\r\nX-WR-CALNAME:Work\r\nEND:VCALENDAR\r\n";

fn folder(name: &str) -> PathBuf {
    let name = format!("derisk-calendar-{name}-{}", std::process::id());
    let dir = std::env::temp_dir().join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn a_file_is_added_hidden_and_removed_and_stays_where_it_was() {
    let dir = folder("file");
    let file = dir.join("a.ics");
    fs::write(&file, WORK).unwrap();
    let shelf = Shelf::at(dir.join("shelf"));
    assert_eq!(shelf.entries().len(), 0);
    let work = shelf.add(Source::File(file.clone())).unwrap();
    assert_eq!((work.name.as_str(), work.shown), ("Work", true));
    let again = shelf.add(Source::File(file.clone()));
    assert!(matches!(again, Err(Problem::Twice)));
    shelf.show(&work, false).unwrap();
    assert!(!shelf.entries()[0].shown);
    for kept in fs::read_dir(dir.join("shelf")).unwrap() {
        let mode = kept.unwrap().metadata().unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
    }
    shelf.remove(&work).unwrap();
    assert_eq!((shelf.entries().len(), file.exists()), (0, true));
    assert_eq!(fs::read_dir(dir.join("shelf")).unwrap().count(), 1);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_changed_file_is_read_again_and_a_lost_one_still_shows() {
    let dir = folder("changed");
    let file = dir.join("a.ics");
    fs::write(&file, WORK).unwrap();
    let shelf = Shelf::at(dir.join("shelf"));
    let entry = shelf.add(Source::File(file.clone())).unwrap();
    assert!(!shelf.refresh(&entry).unwrap());
    let name = || shelf.calendar(&entry).unwrap().name().unwrap().to_owned();
    fs::write(&file, WORK.replace("Work", "Job")).unwrap();
    assert!(shelf.refresh(&entry).unwrap());
    assert_eq!(name(), "Job");
    fs::write(&file, "half a file").unwrap();
    assert!(matches!(shelf.refresh(&entry), Err(Problem::NotCalendar)));
    fs::remove_file(&file).unwrap();
    assert!(!shelf.refresh(&entry).unwrap());
    assert_eq!(name(), "Job");
    fs::remove_dir_all(dir).unwrap();
}

/// A server with one answer, and the link to it.
fn serve(answer: &'static str) -> Source {
    use std::io::{Read as _, Write as _};
    let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let link = format!("http://{}/secret/a.ics", server.local_addr().unwrap());
    std::thread::spawn(move || {
        let (mut client, _) = server.accept().unwrap();
        let _ = client.read(&mut [0; 4096]);
        client.write_all(answer.as_bytes()).unwrap();
    });
    Source::parse(&link).unwrap()
}

#[test]
fn a_link_is_fetched_once_and_its_errors_are_told() {
    let dir = folder("link");
    let shelf = Shelf::at(dir.clone());
    let found =
        serve("HTTP/1.1 200 OK\r\nConnection: close\r\n\r\nBEGIN:VCALENDAR\nEND:VCALENDAR\n");
    let entry = shelf.add(found).unwrap();
    assert_eq!(entry.name.split(':').next(), Some("127.0.0.1"));
    // The server is gone, and is not asked while the copy is new.
    assert!(!shelf.refresh(&entry).unwrap());
    let lost = serve("HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
    assert!(matches!(shelf.add(lost), Err(Problem::Refused(404))));
    let page = serve("HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n<html>Sign in</html>");
    assert!(matches!(shelf.add(page), Err(Problem::NotCalendar)));
    assert_eq!(shelf.entries().len(), 1);
    fs::remove_dir_all(dir).unwrap();
}
