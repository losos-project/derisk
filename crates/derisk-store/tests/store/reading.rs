//! Finding a catalogue that can be read, and fetching one when none can.

use std::sync::Arc;

use derisk_store::StoreModel;

use super::{FIXTURE, fake::Fake};

const FETCH: &str = "update --appstream";

/// A catalogue flatpak wrote whole, but with no app in it.
const EMPTY: &str = "<components version=\"0.8\"></components>";

/// The store on a flatpak with these catalogue files, `fetched` being what
/// a fetch writes over them.
fn store(files: &[(&'static str, &[u8])], fetched: Option<&str>) -> (Arc<Fake>, StoreModel) {
    let fake = Fake::default();
    *fake.files.lock().unwrap() = files.iter().map(|&(end, all)| (end, all.into())).collect();
    *fake.fetched.lock().unwrap() = fetched.map(Into::into);
    Arc::new(fake).loaded()
}

/// The fixture gzipped, and cut short as a full disk or a power cut does.
fn cut() -> Vec<u8> {
    use std::io::Write;
    let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    gz.write_all(FIXTURE.as_bytes()).unwrap();
    let mut bytes = gz.finish().unwrap();
    bytes.truncate(bytes.len() / 2);
    bytes
}

#[test]
fn a_damaged_catalogue_gives_way_to_the_one_beside_it() {
    let half = &FIXTURE.as_bytes()[..FIXTURE.len() / 2];
    for damaged in [&cut()[..], half, EMPTY.as_bytes(), b""] {
        let both = [
            ("appstream.xml.gz", damaged),
            ("appstream.xml", FIXTURE.as_bytes()),
        ];
        let (fake, store) = store(&both, None);
        assert_eq!(store.catalog.as_ref().unwrap().apps().len(), 5);
        assert_eq!(fake.times(FETCH), 0, "nothing had to be fetched");
    }
}

#[test]
fn a_catalogue_none_can_read_is_fetched_once() {
    let (fake, store) = store(&[("appstream.xml.gz", &cut())], Some(FIXTURE));
    assert_eq!(store.catalog.as_ref().unwrap().apps().len(), 5);
    assert!(store.catalog_error.is_none());
    assert_eq!(fake.times(FETCH), 1);
}

#[test]
fn a_refresh_that_leaves_nothing_to_read_says_so() {
    // Fetching goes well, and what it wrote is still no catalogue.
    let (fake, mut store) = store(&[("appstream.xml.gz", &cut())], Some(EMPTY));
    assert!(store.catalog.is_none());
    let why = store.catalog_error.clone().unwrap();
    assert!(why.ends_with("there is no app in it"), "{why}");
    assert_eq!(fake.times(FETCH), 1);

    // Try again: one more fetch, not two.
    store.refresh();
    Fake::settle(&mut store);
    assert_eq!(fake.times(FETCH), 2);
    assert_eq!(store.status, Some(Err(why)));

    *fake.fetched.lock().unwrap() = Some(FIXTURE.into());
    store.refresh();
    Fake::settle(&mut store);
    assert!(store.catalog.is_some() && store.catalog_error.is_none());
    let done = store.status.unwrap().unwrap();
    assert_eq!(done, "Flathub's catalogue is up to date");
}
