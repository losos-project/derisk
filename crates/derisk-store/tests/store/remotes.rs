//! Which remotes the store reads, all as flatpak says.

use std::sync::Arc;

use derisk_store::{Page, StoreModel, flatpak::Exported};

use super::{
    FIXTURE,
    fake::{FLATHUB, Fake, OWN, SHARED},
};

const MINE: &str = "org.example.Mine";

/// A catalogue with one app in it.
fn listing(id: &str, name: &str) -> Vec<u8> {
    format!(
        "<components><component type=\"desktop-application\"><id>{id}</id><name>{name}</name>\
         <icon type=\"cached\" width=\"64\" height=\"64\">{id}.png</icon>\
         <screenshots><screenshot><image type=\"source\">https://apps.example.net/a.png</image>\
         </screenshot></screenshots>\
         <bundle type=\"flatpak\">app/{id}/x86_64/stable</bundle></component></components>"
    )
    .into_bytes()
}

/// The store on Flathub and a remote of this person's, and one that came
/// with a single app's file.
fn store() -> (Arc<Fake>, StoreModel) {
    let fake = Fake::default();
    *fake.remotes.lock().unwrap() = format!(
        "{FLATHUB}\n\
         mine\tMy Apps\toci+https://apps.example.net/list/\tuser,oci\n\
         kate-origin\t-\thttps://kate.example.org/\tuser,no-enumerate\n"
    );
    let here = [
        ("flathub/x86_64/active/appstream.xml.gz", FIXTURE.into()),
        // An OCI remote's is not in a folder called `active`.
        ("mine/x86_64/appstream.xml.gz", listing(MINE, "My Own")),
    ];
    *fake.files.lock().unwrap() = here.into();
    Arc::new(fake).loaded()
}

#[test]
fn every_remote_has_its_apps_in_the_store() {
    let (fake, mut store) = store();
    let catalog = store.catalog.clone().unwrap();
    assert_eq!(catalog.apps().len(), 5);
    let mine = catalog.get(MINE).unwrap();
    assert_eq!(mine.remote().unwrap().title, "My Apps");
    let icon = format!("{OWN}/appstream/mine/x86_64/icons/64x64/{MINE}.png");
    assert_eq!(mine.picture(), Some(icon.as_str()));
    let chess = catalog.get("org.example.Chess").unwrap();
    assert_eq!(chess.remote().unwrap().title, "Flathub");

    // Each from its own, and into the installation that has it.
    store.install(MINE);
    Fake::settle(&mut store);
    assert!(fake.has_run("install --user -y mine app/org.example.Mine/x86_64/stable"));
    store.ask_facts(mine);
    Fake::until(&mut store, "the facts", |store| !store.waiting());
    assert!(fake.has_run("remote-info --user mine app/org.example.Mine/x86_64/stable"));
}

#[test]
fn a_refresh_asks_every_remote_that_lists_its_apps() {
    let (fake, mut store) = store();
    fake.answer("update --appstream --user mine", Err("no signature"));
    store.refresh();
    Fake::settle(&mut store);
    assert_eq!(fake.times("update --appstream --system flathub"), 1);
    assert_eq!(fake.times("update --appstream"), 2);
    // The one that failed is told, and the apps of both are still there.
    assert_eq!(store.status, Some(Err("no signature".into())));
    assert_eq!(store.catalog.unwrap().apps().len(), 5);
}

#[test]
fn a_new_remotes_apps_are_there_once_its_file_was_opened() {
    let (fake, mut store) = Arc::new(Fake::default()).loaded();
    let file = std::env::temp_dir().join(format!("mine-{}.flatpakrepo", std::process::id()));
    std::fs::write(
        &file,
        "[Flatpak Repo]\nTitle=My Apps\nUrl=https://apps.example.net/\n",
    )
    .unwrap();
    let mine = "mine\tMy Apps\thttps://apps.example.net/\tuser";
    *fake.remotes.lock().unwrap() = format!("{FLATHUB}\n{mine}\n");
    store.install_file(&file);
    Fake::settle(&mut store);
    std::fs::remove_file(file).unwrap();
    assert_eq!(fake.times("update --appstream --user mine"), 1);
    assert_eq!(fake.times("update --appstream"), 1);
}

#[test]
fn screenshots_come_from_the_remotes_own_servers_only() {
    let (fake, mut store) = store();
    let shot = |name: &str| format!("https://{name}/a.png");
    let mut files = fake.files.lock().unwrap();
    files.push(("a.png", Vec::new()));
    drop(files);
    let mine = store.catalog.clone().unwrap();
    let mine = mine.get(MINE).unwrap();
    for (server, fetched) in [("apps.example.net", 1), ("elsewhere.example.net", 1)] {
        store.ask_screenshot(mine, &shot(server));
        Fake::until(&mut store, "the picture", |store| !store.waiting());
        assert_eq!(fake.fetches.lock().unwrap().len(), fetched, "{server}");
    }
}

#[test]
fn an_installed_app_no_remote_lists_has_its_own_name_and_icon() {
    const FILES: &str = "org.derisk.files";
    let list = format!(
        "{FILES}\t\tstable\tlosos\tsystem\tfiles\n\
         org.example.Bare\t1\tstable\tlosos\tuser\tBare Thing\tDoes a thing\n"
    );
    for catalogue in [true, false] {
        let fake = Fake::default();
        if !catalogue {
            fake.files.lock().unwrap().clear();
        }
        list.clone_into(&mut fake.installed.lock().unwrap());
        fake.answer("remote-ls --updates", Ok(FILES));
        let icon = format!("{SHARED}/exports/share/icons/hicolor/scalable/apps/{FILES}.svg");
        let menu = Exported {
            name: "Files".into(),
            summary: "Browse files".into(),
            icon: Some(icon.clone()),
        };
        let exports = (format!("{SHARED}/exports/share"), FILES.to_owned());
        fake.exported.lock().unwrap().insert(exports, menu);
        let (_, mut store) = Arc::new(fake).loaded();
        Fake::until(&mut store, "the update", |store| store.updates == [FILES]);
        assert_eq!(store.catalog.is_some(), catalogue);
        assert_eq!(store.name(FILES), "Files");
        assert_eq!(store.name("org.example.Bare"), "Bare Thing");
        let app = store.apps().get(FILES).unwrap().clone();
        assert_eq!(app.component.summary, "Browse files");
        // Chosen once the icon theme has been read, on a thread of its own.
        Fake::until(&mut store, "its picture", |store| {
            store.picture(&app).as_ref() == Some(&icon)
        });
        assert_eq!(store.apps().trial(&app), None);
        store.go(Page::App(FILES.into()));
    }
}
