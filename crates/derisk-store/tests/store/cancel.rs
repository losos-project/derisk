//! Calling off an install, an update or a fetch, and closing the store.

use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use derisk_store::StoreModel;

use super::fake::Fake;

const CHESS: &str = "org.example.Chess";

/// Cancels what the store does once it can be, and waits until it is idle.
fn cancel(store: &mut StoreModel) {
    Fake::until(store, "something to cancel", |store| store.stoppable);
    store.cancel();
    assert!(!store.stoppable && !store.idle());
    Fake::settle(store);
}

/// Whether the store says that what it did was called off.
fn says_cancelled(store: &StoreModel) -> bool {
    store.status == Some(Ok("Cancelled".into()))
}

#[test]
fn an_order_that_is_cancelled_is_no_failure() {
    let (fake, mut store) = Arc::new(Fake::default()).loaded();
    assert!(!store.stoppable, "nothing to cancel");
    store.cancel();
    fake.hold_until_stopped("install");
    store.install(CHESS);
    cancel(&mut store);
    assert!(says_cancelled(&store), "{:?}", store.status);
    assert_eq!(fake.times("install --user"), 0);

    fake.hold_until_stopped("update");
    store.update(None);
    cancel(&mut store);
    assert!(says_cancelled(&store), "{:?}", store.status);

    store.refresh();
    cancel(&mut store);
    assert!(says_cancelled(&store), "{:?}", store.status);
    assert!(store.catalog.is_some());

    // The next order is one of its own.
    fake.answer("install", Ok(""));
    store.install(CHESS);
    Fake::settle(&mut store);
    assert_eq!(store.status, Some(Ok("Installed Chess".into())));
}

#[test]
fn an_app_the_helper_finished_all_the_same_is_shown() {
    let (fake, mut store) = Arc::new(Fake::default()).loaded();
    fake.hold_until_stopped("install");
    store.install(CHESS);
    cancel(&mut store);
    assert!(says_cancelled(&store), "{:?}", store.status);
    assert!(!store.installed.contains_key(CHESS));
    // Flatpak has ended, and its system helper puts the app in place.
    *fake.installed.lock().unwrap() = format!("{CHESS}\t1\tstable\tflathub\tsystem\n");
    Fake::until(&mut store, "the app", |store| {
        store.installed.contains_key(CHESS)
    });
}

#[test]
fn the_check_after_an_update_can_be_cancelled_too() {
    let (fake, mut store) = Arc::new(Fake::default()).loaded();
    fake.answer("update", Ok("Nothing to update.\n"));
    fake.hold_until_stopped("remote-ls --updates");
    store.update(None);
    Fake::until(&mut store, "the check", |store| {
        store.doing.as_deref() == Some("Checking for updates")
    });
    cancel(&mut store);
    assert!(says_cancelled(&store), "{:?}", store.status);
}

#[test]
fn a_first_fetch_that_is_cancelled_can_be_tried_again() {
    let fake = Arc::new(Fake::default());
    fake.files.lock().unwrap().clear();
    fake.hold_until_stopped("update --appstream");
    let mut store = StoreModel::on(fake.clone(), Fake::reviews);
    cancel(&mut store);
    assert_eq!(
        store.catalog_error.as_deref(),
        Some("Fetching it was cancelled.")
    );
    assert_eq!(fake.times("remote-ls flathub"), 0);
}

#[test]
fn a_removal_cannot_be_cancelled() {
    let (fake, mut store) = Arc::new(Fake::default()).loaded();
    store.install(CHESS);
    Fake::settle(&mut store);
    let gate = fake.hold("uninstall");
    store.remove(CHESS);
    Fake::until(&mut store, "the removal", |_| fake.times("uninstall") > 0);
    store.receive();
    assert_eq!(store.doing.as_deref(), Some("Removing Chess"));
    assert!(!store.stoppable);
    store.cancel();
    *gate.lock().unwrap() = Some(Ok(String::new()));
    Fake::settle(&mut store);
    assert_eq!(store.status, Some(Ok("Removed Chess".into())));
}

#[test]
fn a_later_check_ends_the_one_before() {
    let fake = Arc::new(Fake::default());
    fake.hold_until_stopped("remote-ls");
    let (fake, mut store) = fake.loaded();
    fake.answer("remote-ls", Ok(CHESS));
    store.refresh();
    Fake::settle(&mut store);
    Fake::until(&mut store, "the later answer", |store| {
        store.updates == [CHESS]
    });
    assert!(store.updates_error.is_none());
}

#[test]
fn closing_the_store_ends_what_it_runs_first() {
    let fake = Arc::new(Fake::default());
    fake.hold_until_stopped("remote-ls");
    let (fake, mut store) = fake.loaded();
    fake.hold_until_stopped("install");
    store.install(CHESS);
    Fake::until(&mut store, "the install", |store| store.stoppable);
    Fake::until(&mut store, "flatpak", |_| fake.times("install") == 1);
    let closing = Instant::now();
    drop(store);
    // Neither was left running, nor did either have to be waited out.
    assert_eq!(fake.running(), 0);
    assert!(closing.elapsed() < Duration::from_secs(3));
}

#[test]
fn closing_the_store_lets_a_removal_finish() {
    let (fake, mut store) = Arc::new(Fake::default()).loaded();
    store.install(CHESS);
    Fake::settle(&mut store);
    let gate = fake.hold("uninstall");
    store.remove(CHESS);
    Fake::until(&mut store, "flatpak", |_| fake.times("uninstall") == 1);
    let ends = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(200));
        *gate.lock().unwrap() = Some(Ok(String::new()));
    });
    drop(store);
    assert_eq!(fake.running(), 0);
    ends.join().unwrap();
}
