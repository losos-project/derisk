//! Clicks on an item, and whether it takes any.

use tracing::warn;
use zbus::Proxy;

use super::{Item, Seen};
use crate::Change;

impl Item {
    async fn proxy(&self) -> zbus::Result<Proxy<'_>> {
        let (name, path) = (self.name.as_str(), self.path.as_str());
        Proxy::new(&self.bus, name, path, Self::INTERFACE).await
    }

    /// Whether the app does something on a click. libappindicator's items,
    /// Tauri's among them, have only a menu, and say so only by leaving the
    /// method out. One that does not describe itself is taken to.
    pub(super) async fn takes_clicks(&self) -> bool {
        let Ok(proxy) = self.proxy().await else {
            return true;
        };
        let described = proxy.introspect().await;
        described.map_or(true, |xml| {
            !xml.contains(Self::INTERFACE) || xml.contains(r#"name="Activate""#)
        })
    }

    /// Tells the app of a click on `entry` of its menu, or on the icon.
    pub(super) async fn click(&self, seen: &mut Seen, entry: Option<String>) {
        (self.report)(Change::Clicked(self.files.origin().clone()));
        let told = match (entry, &seen.menu) {
            (None, _) => self.activate().await,
            (Some(entry), Some(menu)) => match entry.parse() {
                Ok(entry) => menu.tell(entry, "clicked").await,
                Err(_) => return,
            },
            (Some(_), None) => return,
        };
        match told {
            Err(zbus::Error::MethodError(name, ..))
                if name == "org.freedesktop.DBus.Error.UnknownMethod" =>
            {
                seen.item.opens_menu = true;
                (self.report)(Change::Shown(seen.item.clone()));
            }
            Err(error) => warn!(item = self.id, "a click: {error}"),
            Ok(()) => {}
        }
    }

    async fn activate(&self) -> zbus::Result<()> {
        // Where the click was, which only an app that draws a menu of its
        // own beside it would ask.
        let at = (0_i32, 0_i32);
        self.proxy().await?.call_method("Activate", &at).await?;
        Ok(())
    }
}
