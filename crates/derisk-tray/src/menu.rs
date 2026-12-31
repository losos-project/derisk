//! An item's menu, which its app describes over `com.canonical.dbusmenu`.

mod node;

use derisk_bar::MenuEntry;
use zbus::{Connection, Proxy, Variant};

use node::Node;

/// An app's menu on the bus.
pub(super) struct Menu(Proxy<'static>);

impl Menu {
    /// Its interface.
    pub(super) const INTERFACE: &str = "com.canonical.dbusmenu";
    /// The entry all the others are under.
    const ROOT: i32 = 0;

    /// The menu `name` has at `path`.
    pub(super) async fn at(bus: &Connection, name: &str, path: &str) -> zbus::Result<Self> {
        let menu = Proxy::new_owned(
            bus.clone(),
            name.to_owned(),
            path.to_owned(),
            Self::INTERFACE,
        );
        menu.await.map(Self)
    }

    /// Where it is.
    pub(super) fn path(&self) -> &str {
        self.0.path().as_str()
    }

    /// Has the app fill it in, as many do only once it is about to show.
    pub(super) async fn prepare(&self) {
        // Not every app answers, and none has to.
        let _ = self.0.call_method("AboutToShow", &(Self::ROOT,)).await;
    }

    /// Its entries.
    pub(super) async fn read(&self) -> zbus::Result<Vec<MenuEntry>> {
        let every: [&str; 0] = [];
        let all = (Self::ROOT, -1_i32, &every[..]);
        let (_, root): (u32, Node) = self.0.call("GetLayout", &all).await?;
        Ok(root.entries())
    }

    /// Tells the app that `entry` was chosen.
    pub(super) async fn choose(&self, entry: i32) -> zbus::Result<()> {
        let event = (entry, "clicked", Variant::I32(0), 0_u32);
        self.0.call_method("Event", &event).await.map(drop)
    }
}
