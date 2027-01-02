//! Compatibility's pages over stand-ins for the systems' programs.

use std::{fs, os::unix::fs::PermissionsExt as _, path::Path};

use derisk_gpui_apps::compatibility::Compatibility;
use derisk_gpui_kit::reading::{Screen, Sealed};
use derisk_guests::Guest;
use gpui::AppContext as _;

/// A system's program, which says the status in a file beside it. An answer
/// is kept in another, and a yes begins the download.
struct Program<'a>(&'a Path, Guest);

impl Program<'_> {
    const fn text() -> &'static str {
        r#"#!/bin/sh
case $1 in
  status) read -r line < "$0.status"; echo "$line" ;;
  answer)
    echo "$2" > "$0.answer"
    [ "$2" = no ] || echo '{"state":"setting-up","detail":"12 MB of 34 MB","percent":35,"step":0,"steps":["Download it","Unpack it"]}' > "$0.status"
    ;;
esac
"#
    }

    fn says(&self, status: &str) {
        let file = self.0.join(self.1.command());
        fs::write(file.with_extension("status"), format!("{status}\n")).unwrap();
        fs::write(&file, Self::text()).unwrap();
        fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).unwrap();
    }

    fn answer(&self) -> Option<String> {
        let file = self.0.join(self.1.command()).with_extension("answer");
        Some(fs::read_to_string(file).ok()?.trim().to_owned())
    }
}

/// The app in a window.
struct App(Screen<Compatibility>);

impl App {
    fn open(system: Guest) -> Self {
        let screen = Screen::open(1000.0, |window, cx| {
            cx.new(|cx| Compatibility::new(Some(system), window, cx))
        });
        Self(screen.unwrap())
    }

    /// Whether the app shows `text`, soon.
    fn shows(&mut self, text: &str) -> bool {
        (0..20).any(|_| self.now(text) > 0)
    }

    /// How many lines have `text` now.
    fn now(&mut self, text: &str) -> usize {
        let lines = self.0.lines().unwrap();
        lines.iter().filter(|line| line.contains(text)).count()
    }

    fn press(&mut self, text: &str) {
        assert!(self.0.press(text).unwrap(), "{text} is there");
    }

    /// The words that are there twice, other than names.
    fn twice(&mut self) -> String {
        let names = ["iOS", "macOS", "Apple", "Apple's"];
        let words = self.0.words("Compatibility").unwrap();
        words.twice(&names).to_string()
    }
}

/// What iOS's program says before it was ever set up.
const fn new() -> &'static str {
    r#"{"state":"new","detail":"","question":{"title":"This PC was not made by Apple","text":"It breaks the licence.","answers":[{"id":"yes","label":"Set it up anyway"}]}}"#
}

#[test]
fn a_page_asks_before_it_downloads() {
    Sealed::run("a_page_asks_before_it_downloads", |home| {
        let ios = Program(home, Guest::Ios);
        ios.says(new());
        let mut app = App::open(Guest::Ios);
        assert!(app.shows("Set up"));
        assert_eq!(app.now("licence"), 0);

        app.press("Set up");
        assert!(app.shows("It breaks the licence."));
        assert_eq!(app.now("Setting"), 0, "nothing is being set up yet");
        assert!(app.now("iPhone 14") > 0 && app.now("iOS 27") > 0);
        assert_eq!(app.twice(), "");

        app.press("Cancel");
        assert!(app.shows("Set up"));
        assert_eq!((app.now("licence"), ios.answer()), (0, None));

        app.press("Set up");
        app.press("Set it up anyway");
        assert!(app.shows("12 MB of 34 MB"));
        assert_eq!(ios.answer().as_deref(), Some("yes"));
        assert_eq!(app.now("Setting iOS up"), 1);
        assert_eq!(app.now("licence"), 0);
    });
}

#[test]
fn a_setup_that_waits_elsewhere_is_asked_about_on_the_page() {
    Sealed::run(
        "a_setup_that_waits_elsewhere_is_asked_about_on_the_page",
        |home| {
            let ios = Program(home, Guest::Ios);
            ios.says(&new().replace("\"new\"", "\"setting-up\""));
            let mut app = App::open(Guest::Ios);
            assert!(app.shows("It breaks the licence."));
            assert_eq!((app.now("Waiting"), app.now("Setting")), (1, 0));
            app.press("Cancel");
            assert!(app.shows("iPhone 14"));
            assert_eq!(ios.answer().as_deref(), Some("no"));
        },
    );
}

#[test]
fn macos_is_one_entry_where_the_version_is_picked() {
    Sealed::run("macos_is_one_entry_where_the_version_is_picked", |home| {
        let new = r#"{"state":"new","detail":""}"#;
        Program(home, Guest::MacOs).says(new);
        Program(home, Guest::MacOsArm64).says(new);
        let mut app = App::open(Guest::MacOs);
        assert!(app.shows("27 for Apple silicon"));
        assert!(app.now("15 for Intel") > 0 && app.now("65 GB") == 0);
        assert_eq!(app.twice(), "");
        app.press("27 for Apple silicon");
        assert!(app.shows("65 GB"));
        assert_eq!(app.now("15 for Intel"), 1, "the way back stays");
        assert_eq!(app.twice(), "");
    });
}
