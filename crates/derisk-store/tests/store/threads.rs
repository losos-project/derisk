//! The store working, on a stand-in for flatpak.

use std::{
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use derisk_store::{
    StoreModel,
    flatpak::Flatpak,
    reviews::{Ratings, Review, Reviews},
};

use super::FIXTURE;

/// flatpak as a test wants it: the fixture for a catalogue, a list of what
/// is installed, and a record of what it was asked to run.
#[derive(Default)]
struct Fake {
    ran: Mutex<Vec<String>>,
    installed: Mutex<String>,
    /// The files it was given to keep, by name.
    put: Mutex<Vec<(String, Vec<u8>)>>,
}

impl Flatpak for Fake {
    fn run(&self, args: &[&str], line: &mut dyn FnMut(&str)) -> Result<String, String> {
        self.ran.lock().unwrap().push(args.join(" "));
        match args {
            ["list", ..] => Ok(self.installed.lock().unwrap().clone()),
            ["remote-ls", ..] => Ok("org.example.Paint\n".into()),
            ["install", .., id] => {
                line("Installing 1/1… 50%");
                *self.installed.lock().unwrap() += &format!("{id}\t1\tstable\tflathub\tsystem\n");
                Ok(String::new())
            }
            _ => Ok(String::new()),
        }
    }

    fn read(&self, path: &str) -> Result<Vec<u8>, String> {
        if path.ends_with("appstream.xml.gz") {
            Ok(FIXTURE.as_bytes().to_vec())
        } else {
            Err(format!("{path}: not here"))
        }
    }

    fn open(&self, _: &str) -> Result<(), String> {
        Ok(())
    }

    fn put(&self, name: &str, contents: &[u8]) -> Result<String, String> {
        self.put
            .lock()
            .unwrap()
            .push((name.to_owned(), contents.to_vec()));
        Ok(format!("/run/user/1000/losos-store-files/{name}"))
    }
}

/// Reviews as ODRS would give them, without asking it.
fn canned(id: &str, locale: &str) -> Result<Reviews, String> {
    assert!(!locale.is_empty());
    if id == "org.example.Missing" {
        return Err("not found".into());
    }
    Ok(Reviews {
        ratings: Some(Ratings {
            stars: [1, 0, 2, 5, 9],
        }),
        reviews: vec![Review {
            summary: "Plays well".into(),
            text: "Fast, and the pieces are easy to tell apart.".into(),
            stars: 5,
            author: "Sam".into(),
            date: 1_790_000_000,
            version: "1.2".into(),
        }],
    })
}

/// Takes in what the threads send until the store is idle.
fn settle(store: &mut StoreModel) {
    let deadline = Instant::now() + Duration::from_secs(10);
    store.receive();
    while store.doing.is_some() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
        store.receive();
    }
    assert!(store.doing.is_none(), "the store never finished");
}

#[test]
fn opens_flatpakref_and_flatpakrepo_files() {
    let fake = Arc::new(Fake::default());
    let mut store = StoreModel::on(fake.clone(), canned);
    settle(&mut store);
    let dir = std::env::temp_dir().join(format!("derisk-store-ref-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();

    // An app's file: copied to where flatpak runs, installed from there
    // for this person, and the list read again after.
    let app = dir.join("org.example.Paint.flatpakref");
    std::fs::write(
        &app,
        "[Flatpak Ref]\nName=org.example.Paint\nUrl=https://dl.flathub.org/repo/\n",
    )
    .unwrap();
    store.install_file(&app);
    settle(&mut store);
    // A remote's file: added under its file name.
    let repo = dir.join("example.flatpakrepo");
    std::fs::write(
        &repo,
        "[Flatpak Repo]\nTitle=Example\nUrl=https://example.org/repo/\n",
    )
    .unwrap();
    store.install_file(&repo);
    settle(&mut store);
    // Not one of either: nothing runs.
    let other = dir.join("notes.flatpakref");
    std::fs::write(&other, "hello").unwrap();
    store.install_file(&other);
    settle(&mut store);
    std::fs::remove_dir_all(dir).unwrap();

    let put = fake.put.lock().unwrap();
    let names: Vec<_> = put.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(
        names,
        ["org.example.Paint.flatpakref", "example.flatpakrepo"]
    );
    let ran = fake.ran.lock().unwrap();
    let there = "/run/user/1000/losos-store-files";
    assert!(
        ran.iter().any(|r| *r
            == format!(
                "install --user --noninteractive -y --from {there}/org.example.Paint.flatpakref"
            )),
        "{ran:?}"
    );
    assert!(
        ran.iter().any(|r| *r
            == format!(
                "remote-add --user --if-not-exists --from example {there}/example.flatpakrepo"
            )),
        "{ran:?}"
    );
}

#[test]
fn a_store_without_a_catalogue_says_why() {
    #[derive(Default)]
    struct Nothing;
    impl Flatpak for Nothing {
        fn run(&self, _: &[&str], _: &mut dyn FnMut(&str)) -> Result<String, String> {
            Err("no network".into())
        }
        fn read(&self, path: &str) -> Result<Vec<u8>, String> {
            Err(format!("{path}: missing"))
        }
        fn open(&self, _: &str) -> Result<(), String> {
            Err("no".into())
        }
        fn put(&self, _: &str, _: &[u8]) -> Result<String, String> {
            Err("no".into())
        }
    }
    let mut store = StoreModel::on(Arc::new(Nothing), canned);
    settle(&mut store);
    assert!(store.catalog.is_none());
    assert!(store.catalog_error.is_some());
}
