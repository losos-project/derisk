//! The ID an app goes by: flatpak's, whatever its AppStream data calls it.

use std::sync::Arc;

use derisk_store::{Catalog, StoreModel, appstream, flatpak::Installed};

use super::fake::Fake;

/// Kate and Telegram as Flathub's catalogue lists them: Kate's AppStream ID
/// ends in `.desktop` and its Flatpak's does not, Telegram's Flatpak does.
const CATALOGUE: &str = r#"<components>
  <component type="desktop-application">
    <id>org.kde.kate.desktop</id>
    <name>Kate</name>
    <launchable type="desktop-id">org.kde.kate.desktop</launchable>
    <bundle type="flatpak">app/org.kde.kate/x86_64/stable</bundle>
  </component>
  <component type="desktop-application">
    <id>org.telegram.desktop</id>
    <name>Telegram</name>
    <launchable type="desktop-id">org.telegram.desktop.desktop</launchable>
    <bundle type="flatpak">app/org.telegram.desktop/x86_64/stable</bundle>
  </component>
</components>"#;

fn store() -> (Arc<Fake>, StoreModel) {
    Fake::with(CATALOGUE)
}

#[test]
fn an_app_goes_by_its_flatpaks_id() {
    let language = appstream::Language::default();
    let catalog = Catalog::new(appstream::parse(CATALOGUE.as_bytes(), &language).unwrap());
    let ids: Vec<&str> = catalog.apps().iter().map(|app| app.id()).collect();
    assert_eq!(ids, ["org.kde.kate", "org.telegram.desktop"]);
    assert_eq!(catalog.get("org.kde.kate").unwrap().component.name, "Kate");
    assert!(catalog.get("org.kde.kate.desktop").is_none());
    assert_eq!(catalog.search("org.kde.kate.desktop").len(), 1);
}

#[test]
fn installs_and_knows_an_app_by_its_flatpaks_id() {
    let (fake, mut store) = store();
    let catalog = store.catalog.clone().unwrap();
    let kate = catalog.get("org.kde.kate").unwrap();
    store.install(kate);
    Fake::settle(&mut store);
    assert!(
        fake.has_run("install --system --noninteractive -y flathub org.kde.kate"),
        "{:?}",
        fake.ran
    );
    let installed: Option<&Installed> = store.installed.get(kate.id());
    assert_eq!(installed.unwrap().id, "org.kde.kate");
}

#[test]
fn opens_an_app_by_its_flatpaks_id() {
    let (fake, mut store) = store();
    let catalog = store.catalog.clone().unwrap();
    for id in ["org.telegram.desktop", "org.kde.kate"] {
        store.open(catalog.get(id).unwrap());
        Fake::settle(&mut store);
    }
    assert_eq!(
        *fake.opened.lock().unwrap(),
        ["org.telegram.desktop", "org.kde.kate"]
    );
}
