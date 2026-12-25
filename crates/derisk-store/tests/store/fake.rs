//! A stand-in for flatpak and for the reviews, and waiting for the store.

mod answer;

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use derisk_store::{
    StoreModel,
    flatpak::{Failed, Flatpak},
    reviews::{Ratings, Review, Reviews},
};

use super::FIXTURE;
use answer::Answer;

/// flatpak as a test wants it: a catalogue, a list of what is installed,
/// and a record of what it was asked.
pub struct Fake {
    /// What it was asked to run.
    pub ran: Mutex<Vec<String>>,
    /// What `flatpak list` prints.
    pub installed: Mutex<String>,
    /// The apps it was asked to open.
    pub opened: Mutex<Vec<String>>,
    /// The files it was given to keep, by name.
    pub put: Mutex<Vec<(String, Vec<u8>)>>,
    /// The catalogue's files, by the end of their paths.
    pub files: Mutex<Vec<(&'static str, Vec<u8>)>>,
    /// What fetching the catalogue writes over them, or nothing.
    pub fetched: Mutex<Option<Vec<u8>>>,
    /// Its answers to the runs that start so.
    answers: Mutex<HashMap<&'static str, Answer>>,
}

impl Default for Fake {
    fn default() -> Self {
        Self {
            ran: Mutex::default(),
            installed: Mutex::default(),
            opened: Mutex::default(),
            put: Mutex::default(),
            files: Mutex::new(vec![("appstream.xml.gz", FIXTURE.into())]),
            fetched: Mutex::default(),
            answers: Mutex::default(),
        }
    }
}

impl Fake {
    /// One whose catalogue is `xml`, and the store on it, loaded.
    pub fn with(xml: &str) -> (Arc<Self>, StoreModel) {
        let fake = Self::default();
        *fake.files.lock().unwrap() = vec![("appstream.xml.gz", xml.into())];
        Arc::new(fake).loaded()
    }

    /// The store on this flatpak, loaded.
    pub fn loaded(self: Arc<Self>) -> (Arc<Self>, StoreModel) {
        let mut store = StoreModel::on(self.clone(), Self::reviews);
        Self::settle(&mut store);
        (self, store)
    }

    /// Whether it was asked to run exactly `what`.
    pub fn has_run(&self, what: &str) -> bool {
        self.ran.lock().unwrap().iter().any(|ran| ran == what)
    }

    /// How often it was asked to run something starting with `what`.
    pub fn times(&self, what: &str) -> usize {
        let ran = self.ran.lock().unwrap();
        ran.iter().filter(|ran| ran.starts_with(what)).count()
    }

    /// Reviews as ODRS would give them, without asking it.
    pub fn reviews(id: &str, locale: &str) -> Result<Reviews, String> {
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

    /// Takes in what the threads send until `done` says so.
    pub fn until(store: &mut StoreModel, what: &str, done: impl Fn(&StoreModel) -> bool) {
        let deadline = Instant::now() + Duration::from_secs(10);
        store.receive();
        while !done(store) {
            assert!(Instant::now() < deadline, "never came: {what}, {store:?}");
            std::thread::sleep(Duration::from_millis(5));
            store.receive();
        }
    }

    /// Takes in what the threads send until the store is idle.
    pub fn settle(store: &mut StoreModel) {
        Self::until(store, "idle", StoreModel::idle);
    }
}

impl Flatpak for Fake {
    fn run(&self, args: &[&str], line: &mut dyn FnMut(&str)) -> Result<String, String> {
        self.ran.lock().unwrap().push(args.join(" "));
        if let Some(answer) = self.answered(&args.join(" ")) {
            return answer;
        }
        match args {
            ["list", ..] => Ok(self.installed.lock().unwrap().clone()),
            ["remote-ls", ..] => Ok("org.example.Paint\n".into()),
            ["install", .., id] => {
                line("Installing 1/1… 50%");
                *self.installed.lock().unwrap() += &format!("{id}\t1\tstable\tflathub\tsystem\n");
                Ok(String::new())
            }
            ["update", "--appstream", ..] => {
                if let Some(fetched) = self.fetched.lock().unwrap().clone() {
                    *self.files.lock().unwrap() = vec![("appstream.xml.gz", fetched)];
                }
                Ok(String::new())
            }
            _ => Ok(String::new()),
        }
    }

    fn read(&self, path: &str) -> Result<Vec<u8>, String> {
        let files = self.files.lock().unwrap();
        files
            .iter()
            .find(|(end, _)| path.ends_with(end))
            .map(|(_, bytes)| bytes.clone())
            .ok_or_else(|| format!("{path}: not here"))
    }

    fn open(&self, id: &str, failed: Failed) -> Result<(), String> {
        self.opened.lock().unwrap().push(id.to_owned());
        if let Some(Err(why)) = self.answered(&format!("run {id}")) {
            failed(why);
        }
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
