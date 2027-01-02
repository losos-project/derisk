//! The store's model, which the GPUI window draws: it loads, pages and
//! orders without any window.

use std::{
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use derisk_store::{
    Category, Page, Said, StoreModel,
    flatpak::{Failed, Flatpak, Stop},
    reviews::{Ratings, Reviews},
};

/// flatpak as the model sees it: the fixture for a catalogue, one app
/// installed, and a record of what it was asked to run.
#[derive(Default)]
struct Fake {
    ran: Mutex<Vec<String>>,
    installed: Mutex<String>,
}

impl Flatpak for Fake {
    fn run(&self, args: &[&str], _: &Stop, _: &mut dyn FnMut(&str)) -> Result<String, String> {
        self.ran.lock().unwrap().push(args.join(" "));
        match args {
            ["remotes", ..] => {
                Ok("flathub\tFlathub\thttps://dl.flathub.org/repo/\tsystem\n".into())
            }
            ["--installations"] => Ok("/srv/flatpak\n".into()),
            ["list", ..] => Ok(self.installed.lock().unwrap().clone()),
            ["remote-ls", ..] => Ok("org.example.Paint\n".into()),
            ["install", .., app] => {
                // A whole ref has the ID second, between its slashes.
                let id = app.split('/').nth(1).unwrap_or(app);
                let row = [id, "\t1\tstable\tflathub\tsystem\n"];
                self.installed.lock().unwrap().extend(row);
                Ok(String::new())
            }
            _ => Ok(String::new()),
        }
    }

    fn read(&self, path: &str) -> Result<Vec<u8>, String> {
        if path.ends_with("appstream.xml.gz") {
            Ok(include_bytes!("data/appstream.xml").to_vec())
        } else {
            Err(format!("{path}: not here"))
        }
    }

    fn fetch(&self, address: &str) -> Result<Vec<u8>, String> {
        Err(format!("{address}: not here"))
    }

    fn open(&self, _: &str, _: Failed) -> Result<(), String> {
        Ok(())
    }

    fn put(&self, name: &str, _: &[u8]) -> Result<String, String> {
        Ok(format!("/run/{name}"))
    }
}

fn canned() -> Reviews {
    Reviews {
        ratings: Some(Ratings {
            stars: [0, 0, 0, 0, 3],
        }),
        reviews: Vec::new(),
    }
}

/// Takes in what the threads send until the model is idle.
fn settle(model: &mut StoreModel) {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        model.receive();
        if (model.idle() && !model.waiting()) || Instant::now() > deadline {
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(model.idle(), "the model never settled");
}

#[test]
fn loads_pages_and_orders_without_a_window() {
    let fake = Arc::new(Fake::default());
    let mut model = StoreModel::on(fake.clone(), |_, _| Ok(canned()));
    assert!(model.doing.is_some() && !model.idle());
    settle(&mut model);
    assert_eq!(model.catalog.as_ref().unwrap().apps().len(), 4);
    assert_eq!(model.name("org.example.Chess"), "Chess");
    assert_eq!(model.name("org.example.Nothing"), "org.example.Nothing");

    {
        let ran = fake.ran.lock().unwrap();
        let list = "list --app --columns=application,version,branch,origin,installation,\
                    name,description";
        assert!(ran.iter().any(|run| run == list), "{ran:?}");
    }

    // Pages stack up Back; sections replace each other.
    model.go(Page::Category(Category::Games, None));
    model.go(Page::App("org.example.Chess".into()));
    model.back();
    assert_eq!(model.page, Page::Category(Category::Games, None));
    model.go(Page::Category(Category::Games, Some("Arcade".into())));
    model.back();
    assert_eq!(model.page, Page::Explore);
    model.back();
    assert_eq!(model.page, Page::Explore);

    // The search replaces the page while the field holds something.
    assert!(!model.searching());
    model.query = "chess".into();
    assert!(model.searching());
    assert_eq!(model.found(), ["org.example.Chess"]);
    model.go(Page::Installed);
    assert!(!model.searching());

    // Reviews are asked for once, and arrive.
    model.ask_reviews("org.example.Chess");
    assert!(matches!(model.said["org.example.Chess"], Said::Asked));
    settle(&mut model);
    assert!(matches!(model.said["org.example.Chess"], Said::Ready(_)));

    // Install: busy at once, the list read again after, and one order at a
    // time.
    model.install("org.example.Chess");
    assert!(!model.idle());
    settle(&mut model);
    assert!(model.installed.contains_key("org.example.Chess"));
    let ran = fake.ran.lock().unwrap();
    assert!(
        ran.iter()
            .any(|run| run == "install --system -y flathub app/org.example.Chess/x86_64/stable"),
        "{ran:?}"
    );
}
