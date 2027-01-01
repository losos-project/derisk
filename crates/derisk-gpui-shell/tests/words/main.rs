//! The search shows no word twice.

mod notifications;

use std::sync::Arc;

use derisk_geom::geom::rect;
use derisk_gpui_kit::reading::{Screen, Sealed};
use derisk_gpui_shell::{
    icon::Icon,
    overlay::{Overlay as _, Pace},
    palette::{Body, Chat, Detail, Mark, Palette, PaletteView, Place, Row, Step, Turn},
};
use derisk_shell::{
    palette::{self, App, Category, Entry, Part},
    prompt::{Press, Prompt},
    shell::Shell,
};
use gpui::AppContext as _;

/// A search over a desktop.
struct Search {
    shell: Shell,
    prompt: Prompt,
    screen: Screen<PaletteView>,
    /// Counts what was typed, so that the view takes it over each time.
    shown: u64,
    /// What two things are called.
    shared: Vec<&'static str>,
}

impl Search {
    /// Where a window can go, which the commands that put it there name.
    fn places() -> [&'static str; 6] {
        ["Snap", "Half", "Left", "Right", "Top", "Bottom"]
    }

    fn open() -> Self {
        let app = |name: &str| App {
            id: name.to_lowercase(),
            name: name.into(),
            summary: String::new(),
            icon: String::new(),
            keywords: String::new(),
            actions: Vec::new(),
        };
        let own = ["Files", "Settings", "Store", "Terminal", "Editor"];
        let mut prompt = Prompt::default();
        prompt.apps = own.map(app).into();
        prompt.apps.push(app("Firefox"));
        let own = own.map(|name| (name.to_lowercase(), Part::Apps.group()));
        prompt.groups = own.into_iter().collect();
        let mut shell = Shell::new(rect(0, 0, 1280, 800), false);
        shell.map_window("terminal", "sh");
        prompt.follow(&shell);
        let build = |_: &mut gpui::Window, cx: &mut gpui::App| {
            cx.new(|cx| PaletteView::new(Arc::new(|_| {}), cx))
        };
        Self {
            shell,
            prompt,
            screen: Screen::open(680.0, build).unwrap(),
            shown: 0,
            shared: Self::places().into(),
        }
    }

    /// `above` is the name of the last group listed before it.
    fn row(entry: Entry, above: &str) -> Row {
        let (place, detail) = match entry.place() {
            palette::Place::Alone => (Place::Alone, entry.detail.as_str()),
            palette::Place::Folded => (Place::Folded, entry.detail.as_str()),
            palette::Place::Open => (Place::Open, entry.detail.as_str()),
            palette::Place::Within => (Place::Within, entry.detail_within(above)),
        };
        Row {
            place,
            detail: match (entry.category, &entry.group) {
                (Category::Notification, None) => Detail::Came(detail.to_owned()),
                _ => Detail::State(detail.to_owned()),
            },
            key: entry.key(),
            heading: entry.category.heading(),
            icon: Icon::Action(String::new()),
            title: entry.title,
            shortcut: None,
        }
    }

    /// Types `typed`, and finds no word twice but in what was `typed`.
    fn reads_once(&mut self, typed: &str) {
        self.prompt.typed(typed);
        let mut group = String::new();
        let rows = self.prompt.rows(&self.shell).into_iter().map(|entry| {
            if entry.group.is_some() {
                group.clone_from(&entry.title);
            }
            Self::row(entry, &group)
        });
        self.shows_once(typed, Body::Search(rows.collect(), self.prompt.selected()));
    }

    /// Shows `body`, and finds no word twice but in what was `typed`.
    fn shows_once(&mut self, typed: &str, body: Body) {
        self.shown += 1;
        let palette = Palette {
            revision: self.shown,
            query: typed.to_owned(),
            width: 680.0,
            height: 5000.0,
            pace: Pace {
                speed: 1.0,
                still: true,
            },
            body,
            message: None,
        };
        let shown = self.screen.update(|view, window, cx| {
            view.show(Some(palette), window, cx);
        });
        shown.unwrap();
        let mut named: Vec<_> = typed.split(' ').collect();
        named.extend(&self.shared);
        let twice = self.screen.words("").unwrap().twice(&named);
        assert!(twice.is_empty(), "{typed:?} shows twice:\n{twice}");
    }
}

#[test]
fn no_word_is_twice_in_the_search() {
    Sealed::run("no_word_is_twice_in_the_search", |_| {
        let mut search = Search::open();
        for typed in [
            "",
            "lock",
            "frobnicate",
            ">",
            "@",
            "workspace",
            "open files",
        ] {
            search.reads_once(typed);
        }
    });
}

#[test]
fn no_word_is_twice_in_an_open_group() {
    Sealed::run("no_word_is_twice_in_an_open_group", |_| {
        let mut search = Search::open();
        // The app, and its window.
        search.shared.push("Terminal");
        let rows = search.prompt.rows(&search.shell);
        let groups: Vec<_> = rows.iter().filter(|row| row.group.is_some()).collect();
        assert_eq!(groups.len(), 3);
        for group in groups {
            search.prompt.press(Press::Row(group.key()), &search.shell);
            let open = search.prompt.rows(&search.shell);
            assert!(open.len() > rows.len(), "{} opens", group.title);
            search.reads_once("");
            search.prompt.press(Press::Fold, &search.shell);
        }
    });
}

#[test]
fn no_word_is_twice_in_the_conversation() {
    Sealed::run("no_word_is_twice_in_the_conversation", |_| {
        let mut search = Search::open();
        search.shows_once("", Body::Chat(Chat::default()));
        let turn = Turn {
            id: 1,
            who: "You",
            request: "open files".to_owned(),
            steps: vec![Step {
                label: "Open Files".to_owned(),
                mark: Mark::Done,
            }],
            reply: "Done.".to_owned(),
            failed: false,
            settled: true,
            fresh: false,
        };
        let chat = Chat {
            turns: vec![turn],
            ..Chat::default()
        };
        search.shows_once("open files", Body::Chat(chat));
    });
}
