//! A stand-in for flatpak and for the reviews, and waiting for the store.

mod answer;

use std::{
    collections::HashMap,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    time::{Duration, Instant},
};

use derisk_store::{
    StoreModel,
    flatpak::{Exported, Failed, Flatpak, Stop, Stops},
    reviews::{Ratings, Review, Reviews},
};

use super::FIXTURE;
use answer::Answer;

/// The folder of the installation that everyone has.
pub const SHARED: &str = "/srv/flatpak";
/// That of this person's.
pub const OWN: &str = "/home/sam/apps";
/// How `flatpak remotes` prints Flathub.
pub const FLATHUB: &str = "flathub\tFlathub\thttps://dl.flathub.org/repo/\tsystem";

/// flatpak as a test wants it: a catalogue, a list of what is installed,
/// and a record of what it was asked.
pub struct Fake {
    /// What it was asked to run.
    pub ran: Mutex<Vec<String>>,
    /// What `flatpak remotes` prints.
    pub remotes: Mutex<String>,
    /// What installed apps put in the desktop's menu, by the folder with
    /// the files and their ID.
    pub exported: Mutex<HashMap<(String, String), Exported>>,
    /// What `flatpak list` prints.
    pub installed: Mutex<String>,
    /// The apps it was asked to open.
    pub opened: Mutex<Vec<String>>,
    /// The addresses it was asked to fetch.
    pub fetches: Mutex<Vec<String>>,
    /// The files it was given to keep, by name.
    pub put: Mutex<Vec<(String, Vec<u8>)>>,
    /// The catalogue's files, by the end of their paths.
    pub files: Mutex<Vec<(&'static str, Vec<u8>)>>,
    /// What fetching the catalogue writes over them, or nothing.
    pub fetched: Mutex<Option<Vec<u8>>>,
    /// How many of its runs have not ended.
    running: AtomicUsize,
    /// Its answers to the runs that start so.
    answers: Mutex<HashMap<&'static str, Answer>>,
}

impl Default for Fake {
    fn default() -> Self {
        Self {
            ran: Mutex::default(),
            remotes: Mutex::new(format!("{FLATHUB}\n")),
            exported: Mutex::default(),
            installed: Mutex::default(),
            opened: Mutex::default(),
            fetches: Mutex::default(),
            put: Mutex::default(),
            files: Mutex::new(vec![("appstream.xml.gz", FIXTURE.into())]),
            fetched: Mutex::default(),
            running: AtomicUsize::new(0),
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
        assert_ne!(locale, "");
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
    pub fn until(store: &mut StoreModel, what: &str, done: impl Fn(&mut StoreModel) -> bool) {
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
        Self::until(store, "idle", |store| store.idle());
    }

    /// How many of its runs have not ended.
    pub fn running(&self) -> usize {
        self.running.load(Ordering::SeqCst)
    }
}

impl Flatpak for Fake {
    fn run(
        &self,
        args: &[&str],
        stop: &Stop,
        line: &mut dyn FnMut(&str),
    ) -> Result<String, String> {
        let _running = stop.running().ok_or("Cancelled")?;
        self.running.fetch_add(1, Ordering::SeqCst);
        let all = args.join(" ");
        self.ran.lock().unwrap().push(all.clone());
        let answer = self.answered(&all, stop);
        let answer = answer.unwrap_or_else(|| Ok(self.act(args, line)));
        self.running.fetch_sub(1, Ordering::SeqCst);
        answer
    }

    fn read(&self, path: &str) -> Result<Vec<u8>, String> {
        let files = self.files.lock().unwrap();
        files
            .iter()
            .find(|(end, _)| path.ends_with(end))
            .map(|(_, bytes)| bytes.clone())
            .ok_or_else(|| format!("{path}: not here"))
    }

    fn exported(&self, exports: &str, id: &str) -> Option<Exported> {
        let of = (exports.to_owned(), id.to_owned());
        self.exported.lock().unwrap().get(&of).cloned()
    }

    fn fetch(&self, address: &str) -> Result<Vec<u8>, String> {
        self.fetches.lock().unwrap().push(address.to_owned());
        self.read(address)
    }

    fn open(&self, id: &str, failed: Failed) -> Result<(), String> {
        self.opened.lock().unwrap().push(id.to_owned());
        if let Some(Err(why)) = self.answered(&format!("run {id}"), &Stops::default().next()) {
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
