//! The search shows no word twice.

use std::sync::Arc;

use derisk_geom::geom::rect;
use derisk_gpui_kit::reading::{Screen, Sealed};
use derisk_gpui_shell::{
    icon::Icon,
    overlay::{Overlay as _, Pace},
    palette::{Body, Chat, Detail, Kind, Mark, Palette, PaletteView, Row, Step, Turn},
};
use derisk_shell::{
    notification_stack::centre::Order,
    palette::{App, Entry, Part},
    prompt::{Press, Prompt},
    shell::Shell,
};
use gpui::AppContext as _;
use serde_json::json;

/// A search over a desktop.
struct Search {
    shell: Shell,
    prompt: Prompt,
    screen: Screen<PaletteView>,
    /// Counts what was typed, so that the view takes it over each time.
    shown: u64,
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
        }
    }

    /// Has five notifications come in.
    fn notified(&mut self) {
        let row = |(id, title): (u32, &str)| json!({"id": id, "title": title});
        let came = (1..).zip(["Lunch?", "Invoice", "Backup", "Update", "Meeting"]);
        let data = json!({"notifications": came.map(row).collect::<Vec<_>>()});
        let sources = &mut self.shell.palette_sources;
        let source = Order::source().into();
        sources.register(source, data, Some(1)).unwrap();
    }

    fn row(entry: Entry) -> Row {
        Row {
            key: entry.key(),
            heading: entry.category.heading(),
            icon: Icon::Action(String::new()),
            kind: match entry.order() {
                Some(Order::Open { .. }) => Kind::Notification,
                _ if entry.group.is_some() => Kind::Group,
                _ => Kind::One,
            },
            title: entry.title,
            detail: Detail::State(entry.detail),
            shortcut: None,
        }
    }

    /// Types `typed`, and finds no word twice but in what was `typed`.
    fn reads_once(&mut self, typed: &str) {
        self.prompt.typed(typed);
        let rows = self.prompt.rows(&self.shell).into_iter().map(Self::row);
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
            inside: self.prompt.inside().map(|group| group.name.clone()),
        };
        let shown = self.screen.update(|view, window, cx| {
            view.show(Some(palette), window, cx);
        });
        shown.unwrap();
        let mut named: Vec<_> = typed.split(' ').collect();
        named.extend(Self::places());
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
        let rows = search.prompt.rows(&search.shell);
        let groups: Vec<_> = rows.iter().filter(|row| row.group.is_some()).collect();
        assert_eq!(groups.len(), 3);
        for group in groups {
            search.prompt.press(Press::Row(group.key()), &search.shell);
            assert!(search.prompt.inside().is_some());
            search.reads_once("");
            search.prompt.press(Press::Back, &search.shell);
        }
    });
}

#[test]
fn no_word_is_twice_beside_notifications() {
    Sealed::run("no_word_is_twice_beside_notifications", |_| {
        let mut search = Search::open();
        search.notified();
        for typed in ["", "backup", "notification"] {
            search.reads_once(typed);
        }
        search.prompt.typed("");
        let rows = search.prompt.rows(&search.shell);
        let group = rows.iter().find(|row| row.group.is_some()).unwrap();
        search.prompt.press(Press::Row(group.key()), &search.shell);
        assert_eq!(search.prompt.rows(&search.shell).len(), 5);
        search.reads_once("");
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
