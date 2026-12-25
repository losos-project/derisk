//! The index on disk: what is put in it is found, by name and by text, and
//! what is taken out is not.

#![cfg(feature = "service")]

use std::{fs, path::PathBuf};

use derisk_index::{
    Match,
    service::store::{Stamp, Store},
};
use tantivy::IndexWriter;

struct Home(PathBuf);

impl Home {
    fn new(name: &str) -> Self {
        let dir =
            std::env::temp_dir().join(format!("derisk-index-store-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("home/notes")).unwrap();
        Self(dir)
    }

    fn home(&self) -> PathBuf {
        self.0.join("home")
    }

    fn put(&self, store: &Store, writer: &IndexWriter, rel: &str, text: Option<&str>) {
        let path = self.home().join(rel);
        if let Some(text) = text {
            fs::write(&path, text).unwrap();
        } else {
            fs::create_dir_all(&path).unwrap();
        }
        let stamp = Stamp::of(&fs::metadata(&path).unwrap());
        store.put(writer, &path, stamp, text).unwrap();
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn names(matches: &[Match]) -> Vec<String> {
    matches
        .iter()
        .map(|m| m.path.file_name().unwrap().to_string_lossy().into_owned())
        .collect()
}

#[test]
fn finds_files_by_name_and_by_text() {
    let home = Home::new("search");
    let store = Store::open(&home.0.join("index"), &home.home()).unwrap();
    let mut writer = store.writer().unwrap();
    home.put(
        &store,
        &writer,
        "notes/groceries.txt",
        Some("Buy milk\n\nand the Café's eggs\n"),
    );
    home.put(
        &store,
        &writer,
        "notes/budget.md",
        Some("# Q3\nRent 900\nMilk money 12\n"),
    );
    home.put(&store, &writer, "milk", None);
    writer.commit().unwrap();
    store.reload().unwrap();

    // The folder named milk first, then both files by their text.
    let mut found = store.search("milk", 10).unwrap();
    assert_eq!(names(&found)[0], "milk");
    assert!(found[0].folder);
    found[1..].sort_by(|a, b| a.path.cmp(&b.path));
    assert_eq!(names(&found[1..]), ["budget.md", "groceries.txt"]);
    assert_eq!(found[1].line, Some(3));
    assert_eq!(found[1].snippet.as_deref(), Some("Milk money 12"));
    assert_eq!(found[2].line, Some(1));
    assert_eq!(found[2].snippet.as_deref(), Some("Buy milk"));

    // Accents are folded, and the last word may be unfinished.
    let found = store.search("cafe eg", 10).unwrap();
    assert_eq!(names(&found), ["groceries.txt"]);
    assert_eq!(found[0].line, Some(3));
    assert_eq!(found[0].snippet.as_deref(), Some("and the Café's eggs"));

    // A name match needs no line; a folder's name counts as the file's.
    let found = store.search("notes budg", 10).unwrap();
    assert_eq!(names(&found), ["budget.md"]);
    assert_eq!(found[0].line, None);

    // Every word has to be somewhere; a finished word is whole.
    assert_eq!(store.search("milk rent eggs", 10).unwrap().len(), 0);
    assert_eq!(store.search("bud ", 10).unwrap().len(), 0);
}

#[test]
fn folders_go_with_everything_under_them() {
    let home = Home::new("tree");
    let store = Store::open(&home.0.join("index"), &home.home()).unwrap();
    let mut writer = store.writer().unwrap();
    home.put(&store, &writer, "notes", None);
    home.put(&store, &writer, "notes/a.txt", Some("alpha"));
    home.put(&store, &writer, "b.txt", Some("beta"));
    writer.commit().unwrap();
    store.reload().unwrap();

    let all = store.indexed(&home.home(), true).unwrap();
    assert_eq!(all.len(), 3);
    let direct = store.indexed(&home.home(), false).unwrap();
    assert_eq!(direct.len(), 2, "{direct:?}");
    assert!(direct[&home.home().join("notes")].folder);

    store.remove(&writer, &home.home().join("notes"), true);
    writer.commit().unwrap();
    store.reload().unwrap();
    let left = store.indexed(&home.home(), true).unwrap();
    assert_eq!(
        left.keys().collect::<Vec<_>>(),
        [&home.home().join("b.txt")]
    );
}

#[test]
fn another_version_is_built_again() {
    let home = Home::new("version");
    let dir = home.0.join("index");
    {
        let store = Store::open(&dir, &home.home()).unwrap();
        let mut writer = store.writer().unwrap();
        home.put(&store, &writer, "a.txt", Some("alpha"));
        writer.commit().unwrap();
    }
    fs::write(dir.join("VERSION"), "0").unwrap();
    let store = Store::open(&dir, &home.home()).unwrap();
    assert!(store.indexed(&home.home(), true).unwrap().is_empty());
}

#[test]
fn the_directory_is_emptied_where_it_cannot_be_removed() {
    use std::os::unix::fs::PermissionsExt;
    // A read-only parent stands in for the read-only home that
    // CacheDirectory= mounts the index's directory into.
    let home = Home::new("mounted");
    let parent = home.0.join("cache");
    let dir = parent.join("index");
    fs::create_dir_all(dir.join("old")).unwrap();
    fs::write(dir.join("VERSION"), "0").unwrap();
    fs::set_permissions(&parent, fs::Permissions::from_mode(0o555)).unwrap();
    let opened = Store::open(&dir, &home.home());
    fs::set_permissions(&parent, fs::Permissions::from_mode(0o755)).unwrap();
    opened.unwrap();
    assert!(!dir.join("old").exists());
}
