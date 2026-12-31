//! Apps whose menus are a `com.canonical.dbusmenu`.

use std::collections::HashMap;

use derisk_bar::{Menu, MenuEntry};
use mcsapi_compositor::BusMenu;
use tokio::sync::mpsc;
use zbus::{Connection, OwnedVariant, Variant, interface, object_server::SignalEmitter};

use super::Desk;
use crate::Order;

const PATH: &str = "/MenuBar/1";

type Layout = (i32, HashMap<String, OwnedVariant>, Vec<OwnedVariant>);

/// An app with a File menu that it fills in as it opens, as Firefox does.
struct App {
    title: &'static str,
    opened: bool,
    told: mpsc::UnboundedSender<String>,
}

impl App {
    async fn on(desk: &Desk, title: &'static str) -> (Connection, mpsc::UnboundedReceiver<String>) {
        let (told, telling) = mpsc::unbounded_channel();
        let opened = false;
        let app = Self {
            title,
            opened,
            told,
        };
        let app = desk.bus.builder().serve_at(PATH, app).build();
        (app.await.unwrap(), telling)
    }

    fn named(app: &Connection) -> BusMenu {
        BusMenu::Dbusmenu {
            service: app.unique_name().unwrap().to_string(),
            path: PATH.into(),
        }
    }

    fn node(id: i32, label: &str, inside: Option<Vec<Variant<'static>>>) -> Variant<'static> {
        let mut props = HashMap::from([("label", Variant::new(label.to_owned()))]);
        if inside.is_some() {
            props.insert("children-display", Variant::new("submenu"));
        }
        Variant::new((id, props, inside.unwrap_or_default()))
    }

    fn menus(title: &str, entries: Vec<MenuEntry>) -> Vec<Menu> {
        let title = title.to_owned();
        let quit = Menu {
            title: "Quit".into(),
            entries: vec![MenuEntry::item("9", "Quit")],
        };
        vec![Menu { title, entries }, quit]
    }
}

#[interface(name = "com.canonical.dbusmenu")]
impl App {
    /// Like Firefox, it has nothing to do then.
    fn about_to_show(&self, id: i32) -> bool {
        self.opened && id > 9
    }

    fn get_layout(&self, parent: i32, depth: i32, names: Vec<String>) -> (u32, Layout) {
        // All of the menus, which is all that is asked for.
        let all = (parent, depth, names.into_iter().next()) == (0, -1, None);
        let filled = (self.opened && all).then(|| Self::node(2, "_Save", None));
        let inside = filled.into_iter().collect();
        let menus = [
            Self::node(1, self.title, Some(inside)),
            Self::node(9, "Quit", None),
        ];
        let menus = menus.map(|menu| OwnedVariant::try_from(menu).unwrap());
        (1, (0, HashMap::new(), menus.into()))
    }

    fn event(&mut self, id: i32, event: &str, data: Variant<'_>, timestamp: u32) {
        assert_eq!((data, timestamp), (Variant::I32(0), 0));
        self.opened = match event {
            "opened" => true,
            "closed" => false,
            _ => self.opened,
        };
        let _ = self.told.send(format!("{event} {id}"));
    }

    #[zbus(signal)]
    async fn layout_updated(
        emitter: &SignalEmitter<'_>,
        revision: u32,
        parent: i32,
    ) -> zbus::Result<()>;
}

#[tokio::test]
async fn a_menu_is_filled_in_as_it_opens_and_hears_what_was_picked() {
    let Some(mut desk) = Desk::start() else {
        eprintln!("skipped: dbus-daemon did not start");
        return;
    };
    let (app, mut told) = App::on(&desk, "&File").await;
    desk.open(4);
    let menu = Some(App::named(&app));
    desk.tell(Order::Named { window: 4, menu });
    assert_eq!(desk.changed(4).await, App::menus("&File", Vec::new()));

    desk.show(4, "&File").await;
    let filled = App::menus("&File", vec![MenuEntry::item("2", "Save")]);
    assert_eq!(desk.changed(4).await, filled);
    desk.pick(4, "2");
    let heard = [told.recv().await, told.recv().await, told.recv().await];
    let heard = heard.map(Option::unwrap);
    assert_eq!(heard, ["opened 1", "clicked 2", "closed 1"]);
    assert_eq!(desk.changed(4).await, App::menus("&File", Vec::new()));

    let object = app.object_server().interface::<_, App>(PATH).await.unwrap();
    object.get_mut().await.title = "Edit";
    App::layout_updated(object.signal_emitter(), 2, 0)
        .await
        .unwrap();
    assert_eq!(desk.changed(4).await, App::menus("Edit", Vec::new()));

    app.close().await.unwrap();
    assert_eq!(desk.changed(4).await, []);
}

#[tokio::test]
async fn an_app_that_only_registers_its_menus_has_them_too() {
    let Some(mut desk) = Desk::start() else {
        eprintln!("skipped: dbus-daemon did not start");
        return;
    };
    let (app, _told) = App::on(&desk, "File").await;
    // The number is the app's own, and means nothing here.
    Desk::register(&app, 77, PATH).await;
    desk.open(4);
    assert_eq!(desk.changed(4).await, App::menus("File", Vec::new()));
}

#[tokio::test]
async fn nobody_shows_another_programs_menus() {
    let Some(mut desk) = Desk::start() else {
        eprintln!("skipped: dbus-daemon did not start");
        return;
    };
    let (app, _told) = App::on(&desk, "File").await;
    // The window of process 1 names the menus of this one.
    let (window, process) = (4, 1);
    desk.tell(Order::Opened {
        window,
        process,
        app: String::new(),
    });
    let menu = Some(App::named(&app));
    desk.tell(Order::Named { window, menu });
    assert!(!desk.shows(window, "File").await);
    desk.open(5);
    let menu = Some(App::named(&app));
    desk.tell(Order::Named { window: 5, menu });
    assert_eq!(desk.changed(5).await, App::menus("File", Vec::new()));
}
