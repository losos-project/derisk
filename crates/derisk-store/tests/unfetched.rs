use derisk_store::Unfetched;

/// What flatpak 1.18.4 prints for `update --appstream flathub` with no
/// network, without its `error: `.
const OFFLINE: &str = "Error updating appstream2: No such ref 'appstream2/x86_64' in remote \
    flathub; Error updating appstream: No such ref 'appstream/x86_64' in remote flathub";

#[test]
fn no_network_is_not_a_missing_ref() {
    let told = Unfetched::from(OFFLINE.to_owned()).told();
    assert!(told.starts_with("Flathub could not be reached."), "{told}");
}

#[test]
fn any_other_failure_is_told_as_flatpak_said_it() {
    let error = "Remote \"flathub\" not found".to_owned();
    assert_eq!(Unfetched::from(error.clone()).told(), error);
}
