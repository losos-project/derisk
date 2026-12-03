use std::{
    path::PathBuf,
    sync::{
        Arc, Mutex,
        mpsc::{self, Receiver, Sender},
    },
    time::{Duration, Instant},
};

use derisk_store::{
    Catalog, Category, Event,
    appstream::{self, Language},
    flatpak::Flatpak,
    reviews::{Ratings, Review, Reviews},
    worker::Worker,
};
use derisk_tauri::{
    menu,
    shell,
    store::{
        Action, FindKind, Model, Notify, Page, Snapshot, Store, View, model::Change,
        view::category_from_id,
    },
    theme,
};
use mcsapi_ui::egui::ColorImage;

const FIXTURE: &str = include_str!("../../derisk-store/tests/data/appstream.xml");

enum Signal {
    Changed,
    Icon,
}

struct Watch {
    tx: Sender<Signal>,
}

impl Notify for Watch {
    fn snapshot(&self) {
        let _ = self.tx.send(Signal::Changed);
    }

    fn icon(&self, _: &str, _: Option<&str>) {
        let _ = self.tx.send(Signal::Icon);
    }
}

#[derive(Default)]
struct Fake {
    ran: Mutex<Vec<String>>,
    installed: Mutex<String>,
}

impl Flatpak for Fake {
    fn machine(&self) -> Option<&str> {
        Some("flatpak")
    }

    fn run(&self, args: &[&str], line: &mut dyn FnMut(&str)) -> Result<String, String> {
        self.ran.lock().unwrap().push(args.join(" "));
        match args {
            ["list", ..] => Ok(self.installed.lock().unwrap().clone()),
            ["remote-ls", ..] => Ok("org.example.Paint\n".into()),
            ["install", .., id] => {
                line("Installing 1/1… 50%");
                *self.installed.lock().unwrap() += &format!("{id}\t1\tstable\tflathub\tsystem\n");
                Ok(String::new())
            }
            ["uninstall", .., id] => {
                let installed = self.installed.lock().unwrap();
                let kept: Vec<String> = installed
                    .lines()
                    .filter(|line| !line.starts_with(&format!("{id}\t")))
                    .map(str::to_owned)
                    .collect();
                drop(installed);
                *self.installed.lock().unwrap() = kept.join("\n");
                Ok(String::new())
            }
            _ => Ok(String::new()),
        }
    }

    fn read(&self, path: &str) -> Result<Vec<u8>, String> {
        if path.ends_with("appstream.xml.gz") {
            Ok(FIXTURE.as_bytes().to_vec())
        } else {
            Err(format!("{path}: not here"))
        }
    }

    fn open(&self, _: &str) -> Result<(), String> {
        Ok(())
    }

    fn put(&self, _: &str, _: &[u8]) -> Result<String, String> {
        Ok("/run/user/1000/losos-store-files/file".into())
    }
}

fn canned(id: &str, locale: &str) -> Result<Reviews, String> {
    assert!(!locale.is_empty());
    if id == "org.example.Missing" {
        return Err("not found".into());
    }
    Ok(Reviews {
        ratings: Some(Ratings {
            stars: [1, 0, 2, 5, 9],
        }),
        reviews: vec![Review {
            summary: "Plays well".into(),
            text: "Fast, and the pieces are easy to tell apart.".into(),
            stars: 5,
            author: "Sam".into(),
            date: 1_790_000_000,
            version: "1.2".into(),
        }],
    })
}

fn started() -> (Store, Receiver<Signal>, Arc<Fake>) {
    let fake = Arc::new(Fake::default());
    let worker = Worker::start_with(
        {
            let fake = Arc::clone(&fake);
            move || fake
        },
        canned,
    );
    let (tx, rx) = mpsc::channel();
    let store = Store::on(worker, Watch { tx });
    (store, rx, fake)
}

fn wait_for(
    store: &Store,
    rx: &Receiver<Signal>,
    what: &str,
    mut ready: impl FnMut(&Snapshot) -> bool,
) -> Snapshot {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let snapshot = store.snapshot();
        if ready(&snapshot) {
            return snapshot;
        }
        assert!(
            Instant::now() < deadline,
            "timed out waiting for {what}: {snapshot:?}"
        );
        let left = deadline.saturating_duration_since(Instant::now());
        let _ = rx.recv_timeout(left.min(Duration::from_millis(50)));
    }
}

fn explore(store: &Store, rx: &Receiver<Signal>) -> Snapshot {
    wait_for(store, rx, "the catalogue", |snapshot| {
        matches!(&snapshot.view, View::Explore { .. })
    })
}

#[test]
fn loads_the_catalogue_into_the_sidebar() {
    let (store, rx, _) = started();
    let snapshot = explore(&store, &rx);
    assert_eq!(snapshot.nav.installed_label, "Installed");
    assert_eq!(snapshot.status.refresh.action, Action::Refresh);
    assert_eq!(snapshot.status.refresh.label, "Refresh");
    assert!(snapshot.status.refresh.outline);
    assert_eq!(
        snapshot.status.refresh.tooltip.as_deref(),
        Some("Fetch Flathub's catalogue again and look for updates")
    );
    let View::Explore {
        categories,
        catalog_text,
        ..
    } = snapshot.view
    else {
        panic!("not the explore page");
    };
    let catalog = Catalog::new(appstream::parse(FIXTURE.as_bytes(), &Language::new("C")).unwrap());
    assert_eq!(catalog_text, format!("{} apps on Flathub", catalog.apps().len()));
    let listed: Vec<&str> = categories
        .iter()
        .map(|category| category.id.as_str())
        .collect();
    assert_eq!(
        listed,
        [
            "graphics",
            "audiovideo",
            "games",
            "development",
            "utilities"
        ]
    );
    for category in &categories {
        let id = category_from_id(&category.id).unwrap();
        assert_eq!(category.count, catalog.count(id));
        assert_eq!(category.title, id.name());
        assert_eq!(category.count_text, format!("{} apps", category.count));
    }
    assert_eq!(
        categories
            .iter()
            .map(|category| category.count)
            .sum::<usize>(),
        Category::ALL
            .into_iter()
            .map(|category| catalog.count(category))
            .sum::<usize>()
    );
}

#[test]
fn shows_an_app_with_its_reviews() {
    let (store, rx, _) = started();
    explore(&store, &rx);
    store.go(Page::App {
        id: "org.example.Paint".into(),
    });
    let snapshot = wait_for(&store, &rx, "Paint's reviews", |snapshot| {
        matches!(
            &snapshot.view,
            View::App(app) if app.reviews_state == "ready"
        )
    });
    let View::App(app) = snapshot.view else {
        panic!("not an app page");
    };
    assert_eq!(app.name, "Paint");
    assert_eq!(app.summary, "Draw & paint pictures");
    assert_eq!(app.developer, "Example Studio");
    assert_eq!(app.license, "GPL-3.0-or-later");
    assert!(app.missing.is_none());
    let latest = app.latest.expect("Paint has a release");
    assert_eq!(latest.version, "2.0");
    assert_eq!(app.earlier.len(), 1);
    assert_eq!(app.earlier[0].version, "1.0");
    assert!(
        app.details
            .iter()
            .any(|row| row.label == "App ID" && row.value == "org.example.Paint")
    );
    assert!(
        app.details
            .iter()
            .any(|row| row.label == "Licence" && row.value == "GPL-3.0-or-later")
    );
    assert_eq!(
        app.actions
            .iter()
            .map(|view| view.action)
            .collect::<Vec<_>>(),
        [Action::Install]
    );
    assert!(!app.installed);
    assert!(!app.confirm_remove);
    assert!(
        app.links
            .iter()
            .any(|link| link.name == "Website" && link.url == "https://example.org/paint")
    );
    assert!(
        app.categories
            .iter()
            .any(|category| category.id == "graphics" && category.title == "Graphics & Photography")
    );
    let ratings = app.ratings.expect("Paint has ratings");
    assert_eq!(ratings.total, 17);
    assert!((ratings.average - 72.0 / 17.0).abs() < 1e-4);
    assert_eq!(ratings.stars_text, "★★★★☆");
    assert_eq!(app.reviews.len(), 1);
    assert_eq!(app.reviews[0].summary, "Plays well");
    assert_eq!(app.reviews[0].stars, 5);
}

#[test]
fn installs_and_then_lists_the_app() {
    let (store, rx, fake) = started();
    explore(&store, &rx);
    store
        .act(Action::Install, Some("org.example.Paint".into()))
        .unwrap();
    store.go(Page::Installed);
    let snapshot = wait_for(&store, &rx, "Paint to be installed", |snapshot| {
        matches!(
            &snapshot.view,
            View::Installed { apps, .. } if apps.iter().any(|row| row.card.id == "org.example.Paint")
        )
    });
    let View::Installed { apps, .. } = snapshot.view else {
        panic!("not the installed page");
    };
    let paint = apps
        .iter()
        .find(|row| row.card.id == "org.example.Paint")
        .unwrap();
    assert!(paint.card.installed);
    assert_eq!(paint.card.mark.as_deref(), Some("Installed"));
    assert_eq!(paint.version, "1");
    assert_eq!(paint.installation, "system");
    let ran = fake.ran.lock().unwrap();
    assert!(
        ran.iter()
            .any(|line| line == "install --system --noninteractive -y flathub org.example.Paint"),
        "{ran:?}"
    );
}

#[test]
fn searches_names_first() {
    let (store, rx, _) = started();
    explore(&store, &rx);
    let snapshot = store.search("paint");
    let View::Search { query, apps, .. } = snapshot.view else {
        panic!("not search");
    };
    assert_eq!(query, "paint");
    assert_eq!(
        apps.first().map(|app| app.id.as_str()),
        Some("org.example.Paint")
    );
}

#[test]
fn finds_pages_first_and_commands_by_prefix() {
    let (store, rx, _) = started();
    explore(&store, &rx);

    let all = store.find("");
    assert_eq!(all.rows[0].kind, FindKind::Page);
    assert_eq!(all.rows[0].title, "Explore");
    assert_eq!(all.rows[0].page, Some(Page::Explore));
    assert_eq!(all.rows[1].kind, FindKind::Page);
    assert_eq!(all.rows[1].title, "Installed");
    assert_eq!(all.rows[1].page, Some(Page::Installed));

    let commands = store.find(">ref");
    assert_eq!(commands.rows.len(), 1);
    assert_eq!(commands.rows[0].kind, FindKind::Command);
    assert_eq!(commands.rows[0].title, "Refresh");
    assert_eq!(commands.rows[0].action, Some(Action::Refresh));
    assert!(
        store
            .find(">update")
            .rows
            .iter()
            .all(|row| row.kind == FindKind::Command)
    );
}

#[test]
fn finds_apps_after_pages() {
    let (store, rx, _) = started();
    explore(&store, &rx);
    let found = store.find("paint");
    let paint = found
        .rows
        .iter()
        .find(|row| row.kind == FindKind::App && row.title == "Paint")
        .expect("Paint is in the results");
    assert_eq!(paint.detail, "Draw & paint pictures");
    assert_eq!(
        paint.page,
        Some(Page::App {
            id: "org.example.Paint".into()
        })
    );
    assert_eq!(paint.id.as_deref(), Some("org.example.Paint"));
}

#[test]
fn a_missing_app_has_its_empty_state() {
    let (store, rx, _) = started();
    explore(&store, &rx);
    store.go(Page::App {
        id: "org.example.Missing".into(),
    });
    let snapshot = store.snapshot();
    let View::App(app) = snapshot.view else {
        panic!("not an app page");
    };
    let missing = app.missing.expect("the app is missing");
    assert_eq!(missing.title, "No such app");
    assert_eq!(
        missing.text,
        "org.example.Missing is not in Flathub's catalogue."
    );
    assert!(app.latest.is_none());
    assert!(app.earlier.is_empty());
    assert!(app.details.is_empty());
}

#[test]
fn loading_errors_offer_to_try_again() {
    let mut model = Model::new();
    let _ = model.apply(Event::Catalog(Err("no network".into())));
    let snapshot = model.snapshot(0);
    let View::Loading {
        empty,
        retry,
        error,
        ..
    } = snapshot.view
    else {
        panic!("not a loading page");
    };
    let empty = empty.expect("the error has an empty state");
    assert_eq!(empty.title, "Flathub's catalogue could not be read");
    assert_eq!(empty.text, "no network");
    assert_eq!(error.as_deref(), Some("no network"));
    assert_eq!(retry.action, Action::Refresh);
    assert_eq!(retry.label, "Try again");
}

#[test]
fn parses_the_global_menu_items() {
    assert_eq!(menu::parse_item("go:explore"), Some(menu::MenuItem::Explore));
    assert_eq!(
        menu::parse_item("go:installed"),
        Some(menu::MenuItem::Installed)
    );
    assert_eq!(
        menu::parse_item("go:category:games"),
        Some(menu::MenuItem::Category("games".into()))
    );
    assert_eq!(menu::parse_item("back"), Some(menu::MenuItem::Back));
    assert_eq!(menu::parse_item("find"), Some(menu::MenuItem::Find));
    assert_eq!(menu::parse_item("refresh"), Some(menu::MenuItem::Refresh));
    assert_eq!(
        menu::parse_item("update-all"),
        Some(menu::MenuItem::UpdateAll)
    );
    assert_eq!(menu::parse_item("go:category:"), None);
    assert_eq!(menu::parse_item("elsewhere"), None);
}

#[test]
fn theme_tokens_are_css_colours() {
    let tokens = theme::tokens();
    let colours = [
        &tokens.background,
        &tokens.foreground,
        &tokens.card,
        &tokens.muted,
        &tokens.muted_foreground,
        &tokens.primary,
        &tokens.primary_foreground,
        &tokens.secondary,
        &tokens.hover,
        &tokens.destructive,
        &tokens.destructive_foreground,
        &tokens.border,
        &tokens.ring,
        &tokens.overlay,
        &tokens.field,
    ];
    assert_eq!(colours.len(), 15);
    for colour in colours {
        assert_eq!(colour.len(), 9, "{colour}");
        assert!(colour.starts_with('#'), "{colour}");
        assert!(
            colour[1..].chars().all(|c| c.is_ascii_hexdigit()),
            "{colour}"
        );
    }
}

#[test]
fn only_removes_after_confirming() {
    let (store, rx, fake) = started();
    explore(&store, &rx);
    store
        .act(Action::Install, Some("org.example.Paint".into()))
        .unwrap();
    store.go(Page::Installed);
    wait_for(&store, &rx, "Paint to be installed", |snapshot| {
        matches!(
            &snapshot.view,
            View::Installed { apps, .. } if apps.iter().any(|row| row.card.id == "org.example.Paint")
        )
    });
    let id = Some("org.example.Paint".to_owned());
    store.go(Page::App {
        id: "org.example.Paint".into(),
    });

    assert!(store.act(Action::Remove, id.clone()).is_err());
    assert!(
        !fake
            .ran
            .lock()
            .unwrap()
            .iter()
            .any(|line| line.starts_with("uninstall")),
        "removed without confirming"
    );

    store.act(Action::ConfirmRemove, id.clone()).unwrap();
    let snapshot = store.snapshot();
    let View::App(app) = snapshot.view else {
        panic!("not an app page");
    };
    assert!(app.confirm_remove);
    assert_eq!(
        app.confirm_text.as_deref(),
        Some("Remove Paint? Its data stays until you remove that too.")
    );
    assert_eq!(
        app.actions
            .iter()
            .map(|view| view.action)
            .collect::<Vec<_>>(),
        [Action::Remove, Action::CancelRemove]
    );
    assert_eq!(app.actions[0].label, "Remove");
    assert!(app.actions[0].destructive);
    assert!(app.actions[0].enabled);
    assert_eq!(app.actions[1].label, "Cancel");
    assert!(app.actions[1].outline);
    assert!(app.actions[1].enabled);

    store.act(Action::CancelRemove, None).unwrap();
    let snapshot = store.snapshot();
    let View::App(app) = snapshot.view else {
        panic!("not an app page");
    };
    assert!(!app.confirm_remove);
    assert!(app.confirm_text.is_none());
    assert!(store.act(Action::Remove, id.clone()).is_err());

    store.act(Action::ConfirmRemove, id.clone()).unwrap();
    store.act(Action::Remove, id).unwrap();
    store.go(Page::Installed);
    wait_for(&store, &rx, "Paint to be removed", |snapshot| {
        matches!(
            &snapshot.view,
            View::Installed { apps, .. } if apps.is_empty()
        )
    });
    let ran = fake.ran.lock().unwrap();
    assert!(
        ran.iter()
            .any(|line| line == "uninstall --system --noninteractive -y org.example.Paint"),
        "{ran:?}"
    );
}

#[test]
fn installed_app_offers_removal_and_asks_to_confirm() {
    let (store, rx, fake) = started();
    explore(&store, &rx);
    let id = Some("org.example.Paint".to_owned());
    store.act(Action::Install, id.clone()).unwrap();
    store.go(Page::Installed);
    wait_for(&store, &rx, "Paint to be installed", |snapshot| {
        matches!(
            &snapshot.view,
            View::Installed { apps, .. } if apps.iter().any(|row| row.card.id == "org.example.Paint")
        )
    });
    store.go(Page::App {
        id: "org.example.Paint".into(),
    });
    let snapshot = wait_for(&store, &rx, "Paint's page", |snapshot| {
        matches!(
            &snapshot.view,
            View::App(app) if app.installed && app.reviews_state == "ready"
        )
    });
    let View::App(app) = snapshot.view else {
        panic!("not an app page");
    };
    let actions: Vec<Action> = app.actions.iter().map(|view| view.action).collect();
    assert_eq!(actions.first(), Some(&Action::Open));
    if app.update {
        assert_eq!(
            actions,
            [Action::Open, Action::Update, Action::ConfirmRemove]
        );
    } else {
        assert_eq!(actions, [Action::Open, Action::ConfirmRemove]);
    }

    assert!(store.act(Action::Remove, id.clone()).is_err());
    assert!(
        !fake
            .ran
            .lock()
            .unwrap()
            .iter()
            .any(|line| line.starts_with("uninstall")),
        "removed without confirming"
    );

    store.act(Action::ConfirmRemove, id).unwrap();
    let snapshot = store.snapshot();
    let View::App(app) = snapshot.view else {
        panic!("not an app page");
    };
    assert_eq!(
        app.confirm_text.as_deref(),
        Some("Remove Paint? Its data stays until you remove that too.")
    );
    assert_eq!(
        app.actions
            .iter()
            .map(|view| view.action)
            .collect::<Vec<_>>(),
        [Action::Remove, Action::CancelRemove]
    );
}

#[test]
fn parses_the_command_line() {
    let launch =
        shell::parse_args(["derisk-tauri", "store", "--action", "installed"].map(String::from))
            .unwrap();
    assert_eq!(launch.page, Page::Installed);
    assert!(launch.file.is_none());

    let path = "/tmp/org.example.Paint.flatpakref";
    let launch = shell::parse_args(["derisk-tauri", "store", path].map(String::from)).unwrap();
    assert_eq!(launch.page, Page::Installed);
    assert_eq!(launch.file, Some(PathBuf::from(path)));
}

#[test]
fn turns_an_icon_into_a_data_url() {
    let mut model = Model::new();
    let image = ColorImage::from_rgba_unmultiplied(
        [2, 2],
        &[
            255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 255, 255,
        ],
    );
    let change = model.apply(Event::Icon {
        file: "org.example.Paint.png".into(),
        image: Some(image),
    });
    let Change::Icon { file, url } = change else {
        panic!("the icon event changed nothing");
    };
    assert_eq!(file, "org.example.Paint.png");
    let url = url.expect("the icon became a data URL");
    assert!(url.starts_with("data:image/png;base64,"), "{url}");
    assert_eq!(
        model.icon("org.example.Paint.png").as_deref(),
        Some(url.as_str())
    );
}
