//! Whose menus are a window's.

use derisk_tray::Origin;
use mcsapi_compositor::{BusMenu, GtkMenu};
use tracing::warn;
use zbus::{fdo::DBusProxy, names::BusName};

use crate::{serve::Server, x11};

impl Server {
    /// The program behind `name` on the bus.
    pub(crate) async fn origin(bus: &DBusProxy<'_>, name: &str) -> Option<Origin> {
        let name = BusName::try_from(name).ok()?;
        let process = bus.get_connection_unix_process_id(name).await.ok()?;
        Some(Origin::of(Some(process)))
    }

    /// Where the menus of `window` are, and its app's own name on the bus.
    pub(crate) async fn place(
        &self,
        bus: &DBusProxy<'_>,
        window: u64,
    ) -> Option<(BusMenu, String)> {
        let of = self.windows.get(&window)?;
        let process = of.process?;
        if let Some(menu) = &of.named {
            let (BusMenu::Dbusmenu { service, .. } | BusMenu::Gtk(GtkMenu { service, .. })) = menu;
            let owner = match BusName::try_from(service.as_str()) {
                Ok(name) => bus.get_name_owner(name).await.ok(),
                Err(_) => None,
            };
            if let Some(owner) = owner {
                let origin = Self::origin(bus, owner.as_str()).await;
                if origin.is_some_and(|origin| origin.owns(process)) {
                    return Some((menu.clone(), owner.to_string()));
                }
            }
            warn!(window, "an app named menus that are not its own");
        }
        let before = self.windows.range(..window).map(|(_, other)| other);
        let before = before.filter(|other| other.process == Some(process));
        let (name, path) = if let Some(server) = x11::Server::of(process) {
            let windows = server.windows(self.registered.windows()).await;
            let nth = before.filter(|other| other.app == of.app).count();
            self.registered.of_x11(&windows, &of.app, nth)?
        } else {
            self.registered.of(process, before.count())?
        };
        let menu = BusMenu::Dbusmenu {
            service: name.to_owned(),
            path: path.to_owned(),
        };
        Some((menu, name.to_owned()))
    }
}
