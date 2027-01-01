//! What flatpak and the review service answer.

use derisk_store::flatpak;

#[test]
fn reads_flatpaks_answers() {
    let list = "org.example.Paint\t2.0\tstable\tflathub\tsystem\n\
                org.example.Chess\t\tstable\tflathub\tuser\n\n";
    let installed: Vec<_> = flatpak::parse_installed(list).collect();
    assert_eq!(installed.len(), 2);
    assert_eq!(installed[0].version, "2.0");
    assert_eq!(installed[1].installation, "user");
    assert_eq!(
        flatpak::progress("Installing 1/2… ████▍ 45%  1.2 MB/s"),
        Some(0.45)
    );
    assert_eq!(flatpak::progress("Installing 1/2…"), None);
    // The lines flatpak 1.18.4 prints to a pipe, its bar left out.
    let line = "Installing 1/7… ██▌                  13%  4.1\u{a0}MB/s  00:18";
    assert_eq!(flatpak::progress(line), Some(0.13));
    assert_eq!(flatpak::words(line), "Installing 1/7… 13% 4.1 MB/s 00:18");
    assert_eq!(
        flatpak::words("Looking for matches…"),
        "Looking for matches…"
    );
    assert_eq!(
        flatpak::failure(
            "Looking for matches…\nerror: No remote refs found for ‘x’\n",
            ""
        ),
        "No remote refs found for ‘x’"
    );
    assert_eq!(flatpak::failure("", ""), "It failed without saying why");
    // An update sums up what it said, and a hint is not the reason.
    assert_eq!(
        flatpak::failure(
            "Error: While pulling x: no space\nerror: There were one or more errors\n",
            ""
        ),
        "While pulling x: no space"
    );
    assert_eq!(
        flatpak::failure(
            "error: Remote \"flathub\" not found\nHint: Use flatpak remote-add\n",
            ""
        ),
        "Remote \"flathub\" not found"
    );
}

#[test]
fn several_things_make_one_percentage() {
    let overall = |line, percent| assert_eq!(flatpak::overall(line), percent, "{line}");
    overall("Updating…                        45%  0 bytes/s", Some(45));
    overall("Installing 1/4… ████▍ 50%  1.2 MB/s", Some(12));
    overall("Updating 3/4…", Some(50));
    overall("Uninstalling 4/4… 100%", Some(100));
    overall("Updating appstream data for remote flathub", None);
    overall("Looking for updates…", None);
}

#[test]
fn reads_what_odrs_answers() {
    use derisk_store::reviews::{fetch_body, locale, parse_ratings, parse_reviews};
    let ratings = parse_ratings(
        r#"{"star0": 0, "star1": 37, "star2": 41, "star3": 29, "star4": 30, "star5": 54, "total": 191}"#,
    )
    .unwrap()
    .unwrap();
    assert_eq!(ratings.stars, [37, 41, 29, 30, 54]);
    assert_eq!(ratings.total(), 191);
    let average = ratings.average().unwrap();
    assert!((average - 596.0 / 191.0).abs() < 1e-4, "{average}");
    assert_eq!(parse_ratings(r#"{"star0": 3, "total": 3}"#).unwrap(), None);
    assert!(parse_ratings("<html>").is_err());

    let reviews = parse_reviews(
        r#"[
            {"summary": " Does not load any maps ", "description": "Never loads.", "rating": 40,
             "user_display": "Daniel", "date_created": 1791042655.0, "version": "51.1", "reported": 0},
            {"summary": "spam", "description": "spam", "rating": 100, "reported": 2},
            {"summary": "", "description": "", "rating": 60},
            {"description": "Just text", "rating": 0, "user_display": null}
        ]"#,
    )
    .unwrap();
    assert_eq!(reviews.len(), 2);
    assert_eq!(reviews[0].summary, "Does not load any maps");
    assert_eq!(reviews[0].stars, 2);
    assert_eq!(reviews[0].author, "Daniel");
    assert_eq!(reviews[0].date, 1_791_042_655);
    assert_eq!(reviews[1].stars, 1);
    assert_eq!(reviews[1].author, "");

    assert_eq!(locale("de_DE.UTF-8"), "de_DE");
    assert_eq!(locale("C.UTF-8"), "en_US");
    assert_eq!(locale(""), "en_US");
    let body: serde_json::Value =
        serde_json::from_str(&fetch_body("org.gnome.Maps", "en_US")).unwrap();
    assert_eq!(body["app_id"], "org.gnome.Maps");
    assert_eq!(body["user_hash"].as_str().unwrap(), "0".repeat(40));
    assert_eq!(derisk_store::reviews::stars(3.6), "★★★★☆");
}
