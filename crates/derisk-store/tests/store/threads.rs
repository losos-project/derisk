//! The store working, on a stand-in for flatpak.

use std::sync::Arc;

use derisk_store::{
    StoreModel,
    flatpak::{Failed, Flatpak, Stop},
};

use super::fake::Fake;

#[test]
fn opens_flatpakref_and_flatpakrepo_files() {
    let (fake, mut store) = Arc::new(Fake::default()).loaded();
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
    Fake::settle(&mut store);
    // A remote's file: added under its file name.
    let repo = dir.join("example.flatpakrepo");
    std::fs::write(
        &repo,
        "[Flatpak Repo]\nTitle=Example\nUrl=https://example.org/repo/\n",
    )
    .unwrap();
    store.install_file(&repo);
    Fake::settle(&mut store);
    // Not one of either: nothing runs.
    let other = dir.join("notes.flatpakref");
    std::fs::write(&other, "hello").unwrap();
    store.install_file(&other);
    Fake::settle(&mut store);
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
                "install --user -y --from {there}/org.example.Paint.flatpakref"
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
        fn run(&self, _: &[&str], _: &Stop, _: &mut dyn FnMut(&str)) -> Result<String, String> {
            Err("no network".into())
        }
        fn read(&self, path: &str) -> Result<Vec<u8>, String> {
            Err(format!("{path}: missing"))
        }
        fn fetch(&self, _: &str) -> Result<Vec<u8>, String> {
            Err("Nothing".into())
        }
        fn open(&self, _: &str, _: Failed) -> Result<(), String> {
            Err("no".into())
        }
        fn put(&self, _: &str, _: &[u8]) -> Result<String, String> {
            Err("no".into())
        }
    }
    let mut store = StoreModel::on(Arc::new(Nothing), Fake::reviews);
    Fake::settle(&mut store);
    assert!(store.catalog.is_none());
    assert!(store.catalog_error.is_some());
}
