//! Installing for everyone or for one person, and what is told of failing.

use std::sync::Arc;

use derisk_store::StoreModel;

use super::fake::Fake;

const SYSTEM: &str = "install --system";
const USER: &str = "install --user";

/// Installs Chess with `error` from the installation for everyone.
fn install(error: &str) -> (Arc<Fake>, Result<String, String>) {
    let (fake, mut store) = Arc::new(Fake::default()).loaded();
    fake.answer(SYSTEM, Err(error));
    store.install("org.example.Chess");
    Fake::settle(&mut store);
    (fake, store.status.unwrap())
}

/// Refreshes with `error` from the fetch and `list` from listing Flathub.
fn refresh(error: &str, list: Result<&str, &str>) -> String {
    let (fake, mut store): (Arc<Fake>, StoreModel) = Arc::new(Fake::default()).loaded();
    fake.answer("update --appstream", Err(error));
    fake.answer("remote-ls flathub", list);
    store.refresh();
    Fake::settle(&mut store);
    store.status.unwrap().unwrap_err()
}

#[test]
fn a_person_who_may_not_install_for_everyone_gets_it_alone() {
    for refusal in [
        "Failed to install org.example.Chess: Flatpak system operation Deploy not allowed for user",
        "Flatpak system operation GetRevokefsFd not allowed for user",
        "Failed to install org.example.Chess: Authorization error: Timeout was reached",
        // No system remote of that name.
        "No remote refs found for ‘flathub’",
    ] {
        let (fake, done) = install(refusal);
        assert_eq!(done, Ok("Installed Chess for you".into()), "{refusal}");
        assert!(
            fake.has_run(
                "install --user -y \
                 https://dl.flathub.org/repo/appstream/org.example.Chess.flatpakref"
            ),
            "{:?}",
            fake.ran
        );
    }
}

#[test]
fn any_other_failure_to_install_is_the_one_told() {
    for error in [
        "Not enough disk space to complete this operation",
        "Nothing matches org.example.Chess in remote flathub",
        "Can't fetch summary from disabled remote ‘flathub’",
        "Installing app/org.example.Chess is not allowed by the policy set by your administrator",
    ] {
        let (fake, done) = install(error);
        assert_eq!(done, Err(error.into()));
        assert_eq!(fake.times(USER), 0, "{error}");
    }
    let (fake, done) = install("While fetching https://dl.flathub.org/a: [6] Could not resolve");
    assert!(
        done.unwrap_err()
            .starts_with("Flathub could not be reached.")
    );
    assert_eq!(fake.times(USER), 0);
}

#[test]
fn a_refresh_that_fails_tells_no_network_from_a_remote_set_up_wrong() {
    const HIDDEN: &str = "Error updating appstream2: No such ref 'appstream2/x86_64' in remote \
        flathub; Error updating appstream: No such ref 'appstream/x86_64' in remote flathub";
    let disabled = "Can't fetch summary from disabled remote ‘flathub’";
    assert_eq!(refresh(HIDDEN, Err(disabled)), disabled);
    let offline = "While fetching https://dl.flathub.org/repo/summary.idx: [6] Could not resolve";
    assert!(refresh(HIDDEN, Err(offline)).starts_with("Flathub could not be reached."));
    // Flathub answers, and lacks a catalogue all the same.
    assert_eq!(refresh(HIDDEN, Ok("org.example.Paint")), HIDDEN);
}

#[test]
fn no_order_is_quiet_about_how_far_along_it_is() {
    const CHESS: &str = "org.example.Chess";
    let (fake, mut store) = Arc::new(Fake::default()).loaded();
    // --noninteractive leaves the percentages out.
    for order in [
        StoreModel::install,
        |store: &mut StoreModel, id: &str| store.update(Some(id)),
        StoreModel::remove,
    ] {
        order(&mut store, CHESS);
        Fake::settle(&mut store);
    }
    for ran in [
        "install --system -y flathub app/org.example.Chess/x86_64/stable",
        "update -y org.example.Chess",
        "uninstall --system -y org.example.Chess",
    ] {
        assert!(fake.has_run(ran), "{ran}: {:?}", fake.ran);
    }
}
