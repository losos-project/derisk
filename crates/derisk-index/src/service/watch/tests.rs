//! The watcher's tests, on folders of their own under the temporary one.

use std::{collections::HashSet, fs};

use crossbeam_channel::bounded;
use inotify::Inotify;

use super::*;

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn scratch(name: &str) -> (Scratch, PathBuf) {
    let dir =
        std::env::temp_dir().join(format!("derisk-index-watch-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let home = dir.join("home");
    fs::create_dir_all(home.join("notes")).unwrap();
    fs::create_dir_all(home.join(".secret")).unwrap();
    fs::create_dir_all(home.join("code/target")).unwrap();
    fs::write(home.join("notes/a.txt"), "alpha").unwrap();
    fs::write(home.join(".secret/key"), "beta").unwrap();
    fs::write(home.join("code/.ignore"), "target/\n").unwrap();
    fs::write(home.join("code/target/out.txt"), "gamma").unwrap();
    fs::write(home.join("code/main.rs"), "fn main() {}").unwrap();
    (Scratch(dir), home)
}

/// What the index holds, relative to home.
fn indexed(store: &Store) -> HashSet<PathBuf> {
    store
        .indexed(store.home(), true)
        .unwrap()
        .into_keys()
        .map(|p| p.strip_prefix(store.home()).unwrap().to_owned())
        .collect()
}

fn set(paths: &[&str]) -> HashSet<PathBuf> {
    paths.iter().map(PathBuf::from).collect()
}

#[test]
fn the_walk_skips_hidden_and_ignored_entries() {
    let (dir, home) = scratch("walk");
    let store = Store::open(&dir.0.join("index"), &home).unwrap();
    let inotify = Inotify::init().unwrap();
    let mut indexer = Indexer::new(&store, inotify.watches()).unwrap();
    indexer.walk().unwrap();
    assert_eq!(
        indexed(&store),
        set(&["notes", "notes/a.txt", "code", "code/main.rs"])
    );
    assert_eq!(indexer.folders.len(), 3, "home, notes and code are watched");
}

#[test]
fn other_folders_are_indexed_until_dropped() {
    let (dir, home) = scratch("roots");
    let index = dir.0.join("index");
    let data = dir.0.join("data");
    fs::create_dir_all(&data).unwrap();
    fs::write(data.join("report.txt"), "zeta").unwrap();
    // Hidden, so home's own walk leaves it out and would forget it.
    let secret = home.join(".secret");
    let paths = |store: &Store, text| -> Vec<PathBuf> {
        let found = store.search(text, 5).unwrap();
        found.into_iter().map(|m| m.path).collect()
    };
    {
        let store = Store::open_with(&index, &home, &[data.clone(), secret.clone()]).unwrap();
        let inotify = Inotify::init().unwrap();
        let mut indexer = Indexer::new(&store, inotify.watches()).unwrap();
        indexer.walk().unwrap();
        assert_eq!(paths(&store, "zeta"), [data.join("report.txt")]);
        assert_eq!(paths(&store, "data report"), [data.join("report.txt")]);
        indexer.walk().unwrap();
        assert_eq!(paths(&store, "beta"), [secret.join("key")]);
    }
    let store = Store::open(&index, &home).unwrap();
    let inotify = Inotify::init().unwrap();
    Indexer::new(&store, inotify.watches())
        .unwrap()
        .walk()
        .unwrap();
    assert_eq!(paths(&store, "zeta").len(), 0);
    assert_eq!(paths(&store, "beta").len(), 0);
}

#[test]
fn changes_are_followed() {
    let (dir, home) = scratch("follow");
    let store = Store::open(&dir.0.join("index"), &home).unwrap();
    let mut inotify = Inotify::init().unwrap();
    let mut indexer = Indexer::new(&store, inotify.watches()).unwrap();
    indexer.walk().unwrap();

    let (tx, rx) = bounded(1024);
    std::thread::scope(|s| {
        s.spawn(|| indexer.follow(&rx).unwrap());
        fs::write(home.join("notes/b.txt"), "delta").unwrap();
        fs::create_dir_all(home.join("new/deep")).unwrap();
        fs::write(home.join("new/deep/c.txt"), "epsilon").unwrap();
        fs::rename(home.join("code"), home.join("work")).unwrap();
        fs::remove_file(home.join("notes/a.txt")).unwrap();
        let want = set(&[
            "notes",
            "notes/b.txt",
            "new",
            "new/deep",
            "new/deep/c.txt",
            "work",
            "work/main.rs",
        ]);
        // What `read` does on its thread in the service, here without
        // blocking so the test can stop.
        let mut buffer = [0; 4096];
        let deadline = Instant::now() + Duration::from_secs(10);
        while indexed(&store) != want {
            assert!(Instant::now() < deadline, "index has {:?}", indexed(&store));
            if let Ok(events) = inotify.read_events(&mut buffer) {
                for event in events {
                    tx.send(Change {
                        wd: event.wd.get_watch_descriptor_id(),
                        mask: event.mask,
                        name: event.name.map(ToOwned::to_owned),
                    })
                    .unwrap();
                }
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        drop(tx);
    });
    let found = store.search("epsilon", 5).unwrap();
    assert_eq!(found[0].path, home.join("new/deep/c.txt"));
}
