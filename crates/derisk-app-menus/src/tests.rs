//! The menus of apps on a bus of their own.

mod gtk;
mod qt;

use std::{sync::Arc, time::Duration};

use derisk_bar::{Menu, MenuEntry};
use tokio::sync::{mpsc, oneshot};
use zbus::Connection;

use crate::{Order, registrar::Registrar, serve::Server, test_bus::Bus};

const SOON: Duration = Duration::from_secs(5);

/// The menus of the session under test, and the bus it is on.
struct Desk {
    bus: Bus,
    orders: mpsc::UnboundedSender<Order>,
    changes: mpsc::UnboundedReceiver<(u64, Vec<Menu>)>,
}

impl Desk {
    fn start() -> Option<Self> {
        let bus = Bus::start()?;
        let (told, changes) = mpsc::unbounded_channel();
        let server = Server::new(Arc::new(move |window, menus| {
            let _ = told.send((window, menus));
        }));
        let (orders, ordered) = mpsc::unbounded_channel();
        tokio::spawn(server.serve(bus.builder(), ordered));
        Some(Self {
            bus,
            orders,
            changes,
        })
    }

    fn tell(&self, order: Order) {
        self.orders.send(order).unwrap();
    }

    /// Opens a window of this process, which has the apps in it too.
    fn open(&self, window: u64) {
        let process = std::process::id();
        self.tell(Order::Opened {
            window,
            process,
            app: String::new(),
        });
    }

    /// The next change of `window`'s menus.
    async fn changed(&mut self, window: u64) -> Vec<Menu> {
        let changed = tokio::time::timeout(SOON, self.changes.recv());
        let (of, menus) = changed.await.expect("no menu changed").unwrap();
        assert_eq!(of, window);
        menus
    }

    /// Opens a menu, and waits until it can show.
    async fn show(&self, window: u64, title: &str) {
        assert!(self.shows(window, title).await, "the menu does not show");
    }

    /// Whether there is anybody to fill in a menu.
    async fn shows(&self, window: u64, title: &str) -> bool {
        let (ready, shown) = std::sync::mpsc::channel();
        let title = title.to_owned();
        self.tell(Order::Show {
            window,
            title,
            ready,
        });
        let (done, waited) = oneshot::channel();
        std::thread::spawn(move || done.send(shown.recv_timeout(SOON)));
        waited.await.unwrap().is_ok()
    }

    fn pick(&self, window: u64, item: &str) {
        let item = item.to_owned();
        self.tell(Order::Pick { window, item });
    }

    /// Registers `path` as the menus of the window that `app` knows as
    /// `window`, once there is a registrar.
    async fn register(app: &Connection, window: u32, path: &str) {
        let registrar = zbus::Proxy::new(app, Registrar::NAME, Registrar::PATH, Registrar::NAME);
        let registrar = registrar.await.unwrap();
        let path = zbus::ObjectPath::try_from(path).unwrap();
        while registrar
            .call_method("RegisterWindow", &(window, &path))
            .await
            .is_err()
        {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    }

    fn entries<'menus>(menus: &'menus [Menu], title: &str) -> &'menus [MenuEntry] {
        let menu = menus.iter().find(|menu| menu.title == title);
        &menu.expect("no such menu").entries
    }
}
