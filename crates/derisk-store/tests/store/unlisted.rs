//! Installed apps the catalogue does not list, or without a catalogue.

use std::sync::Arc;

use super::fake::Fake;

const GONE: &str = "org.example.Gone";

/// Opens, updates and removes an app that only `flatpak list` knows, on
/// `fake`.
fn work(fake: Fake) {
    *fake.installed.lock().unwrap() = format!("{GONE}\t1\tstable\tflathub\tuser\n");
    fake.answer("remote-ls --updates", Ok(GONE));
    let (fake, mut store) = Arc::new(fake).loaded();
    assert!(
        store
            .catalog
            .as_ref()
            .is_none_or(|all| all.get(GONE).is_none())
    );
    assert_eq!(store.name(GONE), GONE);

    store.open(GONE);
    Fake::settle(&mut store);
    assert_eq!(*fake.opened.lock().unwrap(), [GONE]);

    store.update(Some(GONE));
    Fake::settle(&mut store);
    assert!(
        fake.ran
            .lock()
            .unwrap()
            .iter()
            .any(|ran| ran.starts_with("update") && ran.ends_with(GONE))
    );

    store.remove(GONE);
    Fake::settle(&mut store);
    assert_eq!(store.status, Some(Ok(format!("Removed {GONE}"))));
    assert!(
        fake.ran
            .lock()
            .unwrap()
            .iter()
            .any(|ran| ran.starts_with("uninstall --user") && ran.ends_with(GONE))
    );
}

#[test]
fn an_app_no_longer_on_flathub_can_be_worked_with() {
    work(Fake::default());
}

#[test]
fn an_app_can_be_worked_with_before_there_is_a_catalogue() {
    let fake = Fake::default();
    fake.files.lock().unwrap().clear();
    work(fake);
}

#[test]
fn an_app_that_is_not_installed_is_not_removed() {
    let (fake, mut store) = Arc::new(Fake::default()).loaded();
    store.remove(GONE);
    Fake::settle(&mut store);
    assert_eq!(fake.times("uninstall"), 0);
}

#[test]
fn an_app_that_comes_with_the_system_is_not_removed() {
    let fake = Fake::default();
    let list = "org.derisk.files\t\tstable\tlosos\tsystem\n\
                us.dasmat.losos.companion\t0.9.1\tstable\tlosos-app\tsystem\n\
                org.derisk.editor\t\tstable\tlosos\tuser\n";
    list.clone_into(&mut fake.installed.lock().unwrap());
    let (fake, mut store) = Arc::new(fake).loaded();
    store.remove("org.derisk.files");
    store.remove("us.dasmat.losos.companion");
    Fake::settle(&mut store);
    assert_eq!(fake.times("uninstall"), 0);
    // One that a person installed for themselves is theirs to remove.
    store.remove("org.derisk.editor");
    Fake::settle(&mut store);
    assert_eq!(fake.times("uninstall"), 1);
}
