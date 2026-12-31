//! The tray, on a bus of its own.

mod app;

use std::{sync::Arc, time::Duration};

use derisk_actions::tray::{Tray, TrayIcon};
use derisk_bar::MenuEntry;
use tokio::sync::mpsc;
use zbus::Connection;

use app::{Chat, Entries, MenuOnly};

use crate::{Change, Host, Pick, test_bus::Bus, watcher::Watcher};

const SOON: Duration = Duration::from_secs(5);

/// The tray under test, and the bus it is on.
struct Desk {
    bus: Bus,
    changes: mpsc::UnboundedReceiver<Change>,
    tray: Tray,
    picks: mpsc::UnboundedSender<Pick>,
}

impl Desk {
    async fn start() -> Option<Self> {
        let bus = Bus::start()?;
        let (told, mut changes) = mpsc::unbounded_channel();
        let host = Host::new(Arc::new(move |change| {
            let _ = told.send(change);
        }));
        tokio::spawn(host.serve(bus.builder()));
        let Some(Change::Ready(picks)) = changes.recv().await else {
            panic!("the tray did not start");
        };
        Some(Self {
            bus,
            changes,
            tray: Tray::default(),
            picks,
        })
    }

    /// Waits until the tray's only item is as `wanted` says, or it has none.
    async fn until(&mut self, wanted: impl Fn(Option<&TrayIcon>) -> bool) -> Option<TrayIcon> {
        let change = tokio::time::timeout(SOON, async {
            while !wanted(self.tray.items().next()) {
                self.changes.recv().await.unwrap().apply(&mut self.tray);
            }
        });
        change.await.expect("the tray did not change");
        self.tray.items().next().cloned()
    }

    fn pick(&self, id: &str, entry: Option<&str>) {
        let (id, entry) = (id.to_owned(), entry.map(str::to_owned));
        self.picks.send(Pick { id, entry }).unwrap();
    }

    /// Registers `service` for the app `app`, once the tray is there.
    async fn register(app: &Connection, service: &str) {
        let watcher = zbus::Proxy::new(app, Watcher::NAME, Watcher::PATH, Watcher::NAME);
        let watcher = watcher.await.unwrap();
        let register = "RegisterStatusNotifierItem";
        while watcher.call_method(register, &(service,)).await.is_err() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        assert!(
            watcher
                .get_property::<bool>("IsStatusNotifierHostRegistered")
                .await
                .unwrap()
        );
    }
}

#[tokio::test]
async fn an_icon_shows_follows_its_app_and_goes_with_it() {
    let Some(mut desk) = Desk::start().await else {
        eprintln!("skipped: dbus-daemon did not start");
        return;
    };
    let (clicks, mut clicked) = mpsc::unbounded_channel();
    let chat = Chat {
        title: "Chat".into(),
        icon: vec![(1, 1, vec![255, 10, 20, 30])],
        clicks,
    };
    let path = "/StatusNotifierItem";
    let app = desk.bus.builder().serve_at(path, chat);
    let app = app.build().await.unwrap();
    let name = app.unique_name().unwrap().to_string();
    Desk::register(&app, &name).await;

    let item = desk.until(|item| item.is_some()).await.unwrap();
    assert_eq!((item.title.as_str(), item.opens_menu), ("Chat", false));
    assert_eq!(item.icon.rgba, [255; 4], "its shape");
    desk.pick(&item.id, None);
    assert_eq!(clicked.recv().await.unwrap(), "icon at 0,0");

    let object = app.object_server().interface::<_, Chat>(path);
    let object = object.await.unwrap();
    object.get_mut().await.title = "Chat (2)".into();
    Chat::new_title(object.signal_emitter()).await.unwrap();
    desk.until(|item| item.is_some_and(|item| item.title == "Chat (2)"))
        .await;

    app.close().await.unwrap();
    assert_eq!(desk.until(|item| item.is_none()).await, None);
}

#[tokio::test]
async fn an_app_with_only_a_menu_opens_it_on_a_click() {
    let Some(mut desk) = Desk::start().await else {
        eprintln!("skipped: dbus-daemon did not start");
        return;
    };
    let (clicks, mut clicked) = mpsc::unbounded_channel();
    let path = "/org/ayatana/NotificationItem/losos";
    let item = MenuOnly {
        id: "losos",
        menu: "/menu",
    };
    let entries = Entries {
        changes: false,
        label: "Open LosOS",
        chosen: clicks,
    };
    let app = desk.bus.builder().serve_at(path, item);
    let app = app.serve_at("/menu", entries).build();
    let app = app.await.unwrap();
    Desk::register(&app, path).await;

    let item = desk.until(|item| item.is_some()).await.unwrap();
    assert_eq!((item.title.as_str(), item.opens_menu), ("losos", true));
    assert_eq!(item.menu, [MenuEntry::item("7", "Open LosOS")]);
    desk.pick(&item.id, Some("7"));
    assert_eq!(clicked.recv().await.unwrap(), "clicked 7 true");
}
