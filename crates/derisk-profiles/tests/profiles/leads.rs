//! Where the search starts, from what the app says.

use derisk_profiles::{Address, Lead, Proof};

fn starts(lead: &Lead) -> Vec<String> {
    let starts = lead.starts();
    starts.iter().map(|it| it.page().to_string()).collect()
}

fn of(id: &str) -> String {
    starts(&Lead::new(id, "App")).join(" ")
}

#[test]
fn an_id_is_read_backwards() {
    for (id, page) in [
        ("io.github.sam.Chess", "https://github.com/sam"),
        ("com.github.sam.chess", "https://github.com/sam"),
        ("io.gitlab.sam.Chess", "https://gitlab.com/sam"),
        ("page.codeberg.sam.Chess", "https://codeberg.org/sam"),
        ("org.gnome.gitlab.sam.Chess", "https://gitlab.gnome.org/sam"),
        (
            "net.sourceforge.chess.Chess",
            "https://chess.sourceforge.io/",
        ),
        ("com.example.Chess", "https://example.com/"),
        ("uk.co.example.Chess", "https://example.co.uk/"),
        ("org._7zip.Archiver", "https://7zip.org/"),
        ("io.github.some_one.Chess", "https://github.com/some-one"),
        // Nobody's: too short to have a name, or a forge's own.
        ("io.github.chess", ""),
        ("chess", ""),
    ] {
        assert_eq!(of(id), page, "{id}");
    }
}

#[test]
fn what_the_app_links_to_comes_after_that() {
    let lead = Lead::new("io.github.sam.Chess", "Chess").with([
        "https://chess.example.org/",
        "https://github.com/sam/chess",
        "https://gitlab.com/others/mirror",
        "http://localhost/",
    ]);
    let all = [
        "https://github.com/sam",
        "https://chess.example.org/",
        "https://gitlab.com/others",
    ];
    assert_eq!(starts(&lead), all);
}

#[test]
fn projects_lead_to_themselves_or_to_who_proved_it() {
    let link = ["https://gitlab.gnome.org/GNOME/maps"];
    let maps = Lead::new("org.gnome.Maps", "Maps").with(link);
    assert!(starts(&maps).is_empty(), "the project is not a person");
    let itself = maps.clone().by("The GNOME Project", Proof::Owner);
    assert_eq!(starts(&itself), ["https://gnome.org/"]);
    let account = Address::new("https://gitlab.gnome.org/sam").unwrap();
    let person = maps.clone().by("Sam", Proof::Account(account));
    assert_eq!(starts(&person), ["https://gitlab.gnome.org/sam"]);
    let group = Address::new("https://gitlab.gnome.org/World/design").unwrap();
    let none: [&str; 0] = [];
    assert_eq!(starts(&maps.by("Sam", Proof::Account(group))), none);
    let team = Address::new("https://invent.kde.org/teams/flathub").unwrap();
    let kig = Lead::new("org.kde.kig", "Kig").by("كِيدِي", Proof::Account(team));
    assert_eq!(starts(&kig), ["https://kde.org/"]);
}

#[test]
fn a_host_of_many_is_nobodys_website() {
    let lead = Lead::new("org.example.Chess", "Chess").with([
        "https://sourceforge.net/projects/chess",
        "https://github.com/packagers/org.example.Chess/issues",
        "https://gitlab.gnome.org/World/chess",
        "https://wiki.gnome.org/Apps/Chess",
        "https://gitlab.gnome.org/sam/chess",
        "https://sam.sourceforge.io/",
    ]);
    let own = [
        "https://example.org/",
        "https://gitlab.gnome.org/sam",
        "https://sam.sourceforge.io/",
    ];
    assert_eq!(starts(&lead), own);
    let named = Lead::new("page.codeberg.samdev.Chess", "Chess");
    let named = named.with(["https://codeberg.org/SamDev/Chess"]);
    assert_eq!(starts(&named), ["https://codeberg.org/SamDev"]);
}
