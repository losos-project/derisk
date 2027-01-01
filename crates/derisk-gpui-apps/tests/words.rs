//! No app shows a word twice.

use std::fmt::Write as _;

use derisk_gpui_apps::{
    calculator::Calculator, compatibility::Compatibility, editor::Editor, files::Files,
    machines::Machines, monitor::Monitor, viewer::Viewer,
};
use derisk_gpui_kit::reading::{Screen, Sealed};
use gpui::{App, AppContext as _, Entity, Render, Window};

/// What the apps show twice.
#[derive(Default)]
struct Found(String);

impl Found {
    /// Opens an app in a window called `title`.
    fn open<V: Render + 'static>(
        &mut self,
        title: &str,
        build: impl FnOnce(&mut Window, &mut App) -> Entity<V>,
    ) -> Screen<V> {
        let mut screen = Screen::open(1000.0, build).unwrap();
        self.read(title, &[], &mut screen);
        screen
    }

    /// Reads what an app shows now. The person and other programs named
    /// `content`.
    fn read<V: Render + 'static>(&mut self, title: &str, content: &[&str], screen: &mut Screen<V>) {
        let twice = screen.words(title).unwrap().twice(content);
        if !twice.is_empty() {
            let lines = screen.lines().unwrap();
            writeln!(self.0, "{title} shows twice:\n{twice}in {lines:#?}").unwrap();
        }
    }

    /// Does nothing more, or says what was found.
    fn nothing(self) {
        assert!(self.0.is_empty(), "{}", self.0);
    }
}

#[test]
fn no_word_is_twice_in_an_app() {
    Sealed::run("no_word_is_twice_in_an_app", |_| {
        let mut found = Found::default();
        found.open("Calculator", |window, cx| {
            cx.new(|cx| Calculator::new(window, cx))
        });
        found.open("Text Editor", |window, cx| {
            cx.new(|cx| Editor::new(None, window, cx))
        });
        found.open("Compatibility", |window, cx| {
            cx.new(|cx| Compatibility::new(None, window, cx))
        });
        found.open("Image Viewer", |window, cx| {
            cx.new(|cx| Viewer::new(None, window, cx))
        });
        let mut machines = found.open("Machines", |window, cx| {
            cx.new(|cx| Machines::new(window, cx))
        });
        if machines.press("Create one").unwrap() {
            found.read("Machines", &[], &mut machines);
        }
        found.nothing();
    });
}

#[test]
fn no_word_is_twice_over_files() {
    Sealed::run("no_word_is_twice_over_files", |home| {
        // Each is in the sidebar and in the list, where it says what it is.
        let folders = ["Documents", "Downloads", "Music", "Pictures", "Videos"];
        for folder in folders {
            std::fs::create_dir_all(home.join(folder)).unwrap();
        }
        let letter = home.join("Letter.txt");
        std::fs::write(&letter, "Dear").unwrap();
        let mut found = Found::default();
        let build =
            |window: &mut Window, cx: &mut App| cx.new(|cx| Editor::new(Some(letter), window, cx));
        let mut editor = Screen::open(1000.0, build).unwrap();
        found.read("Letter.txt", &["Letter", "txt"], &mut editor);
        let build = |window: &mut Window, cx: &mut App| cx.new(|cx| Files::new(None, window, cx));
        let mut files = Screen::open(1000.0, build).unwrap();
        // The menu is called as in every app, and the window after the app.
        let named = [&folders[..], &["File"]].concat();
        found.read("Files", &named, &mut files);
        found.nothing();
    });
}

#[test]
fn no_word_is_twice_over_processes() {
    Sealed::run("no_word_is_twice_over_processes", |_| {
        let build = |window: &mut Window, cx: &mut App| cx.new(|cx| Monitor::new(window, cx));
        let mut monitor = Screen::open(1000.0, build).unwrap();
        let mut found = Found::default();
        // The names of other programs are not the app's words.
        assert!(monitor.press("Filter").unwrap());
        monitor.write("no program is called this").unwrap();
        found.read("System Monitor", &[], &mut monitor);
        assert!(monitor.press("Resources").unwrap());
        found.read("System Monitor", &[], &mut monitor);
        found.nothing();
    });
}
