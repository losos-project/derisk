//! Checking for updates beside the orders, and what is said of them.

use std::{sync::Arc, time::Duration};

use derisk_store::StoreModel;

use super::fake::Fake;

const CHECK: &str = "remote-ls --updates";
const PAINT: &str = "org.example.Paint";
const OFFLINE: &str = "Unable to load summary";

/// The store with Paint installed and an update waiting for it.
fn waiting() -> (Arc<Fake>, StoreModel) {
    let fake = Arc::new(Fake::default());
    *fake.installed.lock().unwrap() = format!("{PAINT}\t1\tstable\tflathub\tsystem\n");
    let (fake, mut store) = fake.loaded();
    Fake::until(&mut store, "the update", |store| store.updates == [PAINT]);
    (fake, store)
}

fn update(store: &mut StoreModel) -> Result<String, String> {
    store.update(Some(PAINT));
    Fake::settle(store);
    store.status.clone().unwrap()
}

#[test]
fn a_check_that_hangs_holds_up_nothing() {
    let fake = Arc::new(Fake::default());
    let first = fake.hold(CHECK);
    // It is idle, with its buttons on, though the check has no answer.
    let (fake, mut store) = fake.loaded();
    store.install("org.example.Chess");
    Fake::settle(&mut store);
    assert!(store.installed.contains_key("org.example.Chess"));

    // The next check answers, and the one before it only then.
    fake.answer(CHECK, Ok("org.example.Chess\n"));
    store.refresh();
    Fake::settle(&mut store);
    Fake::until(&mut store, "the later answer", |store| {
        store.updates == ["org.example.Chess"]
    });
    *first.lock().unwrap() = Some(Ok(PAINT.into()));
    std::thread::sleep(Duration::from_millis(100));
    store.receive();
    assert_eq!(store.updates, ["org.example.Chess"]);
}

#[test]
fn updates_that_cannot_be_checked_stay_and_say_why() {
    let (fake, mut store) = waiting();
    fake.answer(CHECK, Err(OFFLINE));
    store.refresh();
    Fake::until(&mut store, "the reason", |s| s.updates_error.is_some());
    assert_eq!(store.updates_error.as_deref(), Some(OFFLINE));
    assert_eq!(store.updates, [PAINT]);

    fake.answer(CHECK, Ok(""));
    store.refresh();
    Fake::until(&mut store, "no reason", |s| s.updates_error.is_none());
    assert_eq!(store.updates.len(), 0);
}

#[test]
fn nothing_to_update_offline_is_not_up_to_date() {
    let (fake, mut store) = waiting();
    // What flatpak 1.18.4 prints without a network, exiting 0.
    fake.answer("update", Ok("Looking for updates…\n\nNothing to update.\n"));
    fake.answer(CHECK, Err(OFFLINE));
    assert_eq!(update(&mut store), Err(OFFLINE.into()));
    // And when its catalogue is a day old.
    fake.answer(
        "update",
        Ok("Looking for updates…\n\nNothing to update.\n\
            Updating appstream data for remote flathub\n"),
    );
    store.update(None);
    Fake::settle(&mut store);
    assert_eq!(store.status, Some(Err(OFFLINE.into())));
    assert_eq!(store.updates, [PAINT]);

    // Flathub answers, and there is nothing newer after all.
    fake.answer(CHECK, Ok(""));
    assert_eq!(update(&mut store), Ok("Paint is up to date".into()));
    // Or there is, and flatpak still did nothing.
    fake.answer(CHECK, Ok(PAINT));
    assert!(update(&mut store).is_err());
}

#[test]
fn an_updated_app_waits_no_longer() {
    let (fake, mut store) = waiting();
    fake.answer(
        "update",
        Ok("Updating…\nUpdating… 100%\nUpdates complete.\n"),
    );
    // Whatever the check after it finds.
    fake.hold_until_stopped(CHECK);
    assert_eq!(update(&mut store), Ok("Updated Paint".into()));
    assert_eq!(store.updates.len(), 0);
}

#[test]
fn a_list_that_fails_is_not_an_empty_one() {
    let (fake, mut store) = waiting();
    fake.answer("list", Err("Could not run flatpak"));
    store.refresh();
    Fake::settle(&mut store);
    assert!(store.installed.contains_key(PAINT));
    assert_eq!(
        store.installed_error.as_deref(),
        Some("Could not run flatpak")
    );
    assert_eq!(store.updates, [PAINT]);
}
