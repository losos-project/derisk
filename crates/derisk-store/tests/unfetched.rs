//! What is told of a fetch that failed.

use std::sync::Arc;

use derisk_store::{Remote, Unfetched};

/// What flatpak 1.18.4 prints for `update --appstream flathub` with no
/// network, without its `error: `.
const OFFLINE: &str = "Error updating appstream2: No such ref 'appstream2/x86_64' in remote \
    flathub; Error updating appstream: No such ref 'appstream/x86_64' in remote flathub";

/// What is told of `error` on a computer that has Flathub and another
/// remote.
fn told(error: &str) -> String {
    let remotes = "extra\tMore Apps\thttps://apps.example.net/repo/\tsystem\n\
                   flathub\tFlathub\thttps://dl.flathub.org/repo/\tsystem\n";
    let remotes: Vec<_> = Remote::parse(remotes).map(Arc::new).collect();
    Unfetched::new(error.to_owned(), &remotes).told()
}

#[test]
fn no_network_is_not_a_missing_ref() {
    let told = told(OFFLINE);
    assert!(told.starts_with("Flathub could not be reached."), "{told}");
}

#[test]
fn any_other_failure_is_told_as_flatpak_said_it() {
    let error = "Remote \"flathub\" not found";
    assert_eq!(told(error), error);
}

#[test]
fn a_server_that_does_not_answer_is_told_as_that() {
    for (error, server) in [
        // What flatpak 1.18.4 prints without a network, for an install, a
        // flatpakref and one from elsewhere, and when a download stalls.
        (
            "Unable to load summary from remote flathub: While fetching \
             https://dl.flathub.org/repo/summary.idx: [6] Could not resolve hostname",
            "Flathub",
        ),
        (
            "Can't load uri https://example.org/a.flatpakref: While fetching \
             https://example.org/a.flatpakref: [7] Could not connect to server",
            "example.org",
        ),
        (
            "Failed to install org.kde.kate: While pulling app/org.kde.kate/x86_64/stable from \
             remote flathub: While fetching https://dl.flathub.org/repo/deltas/a/b: \
             [28] Timeout was reached",
            "Flathub",
        ),
        (
            "While fetching https://apps.example.net/repo/summary: [7] Could not connect",
            "More Apps",
        ),
        ("Could not resolve hostname", "The server"),
    ] {
        let told = told(error);
        let begins = format!("{server} could not be reached.");
        assert!(told.starts_with(&begins), "{error}: {told}");
    }
}

#[test]
fn a_fetch_that_fails_here_is_not_told_as_offline() {
    for error in [
        "While fetching https://dl.flathub.org/repo/a: [23] Failed writing received data to disk",
        "While fetching https://dl.flathub.org/repo/a: [60] SSL peer certificate was not OK",
        "Unable to load summary from remote flathub: Can't fetch summary from disabled remote",
        "Server returned status 404",
    ] {
        assert_eq!(told(error), error);
    }
}
