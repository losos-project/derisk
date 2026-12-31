//! A menu, which its app describes over `com.canonical.dbusmenu`.

mod node;

use zbus::{Connection, Proxy, Variant};

pub use node::Node;

/// An app's menu on the bus.
pub struct Menu(Proxy<'static>);

impl Menu {
    /// Its interface.
    pub const INTERFACE: &str = "com.canonical.dbusmenu";
    /// The entry all the others are under.
    pub const ROOT: i32 = 0;

    /// The menu `name` has at `path`.
    ///
    /// # Errors
    /// `name` or `path` is none a bus has.
    pub async fn at(bus: &Connection, name: &str, path: &str) -> zbus::Result<Self> {
        let menu = Proxy::new_owned(
            bus.clone(),
            name.to_owned(),
            path.to_owned(),
            Self::INTERFACE,
        );
        menu.await.map(Self)
    }

    /// Where it is.
    #[must_use]
    pub fn path(&self) -> &str {
        self.0.path().as_str()
    }

    /// Has the app fill in what is under `entry`, as many do only once it is
    /// about to show.
    pub async fn prepare(&self, entry: i32) {
        // Not every app answers, and none has to.
        let _ = self.0.call_method("AboutToShow", &(entry,)).await;
    }

    /// Its entries, under one that stands for the menu itself.
    ///
    /// # Errors
    /// The app does not answer, or with something else.
    pub async fn layout(&self) -> zbus::Result<Node> {
        let every: [&str; 0] = [];
        let all = (Self::ROOT, -1_i32, &every[..]);
        let (_, root): (u32, Node) = self.0.call("GetLayout", &all).await?;
        Ok(root)
    }

    /// Tells the app what happened to `entry`: `clicked`, `opened` or
    /// `closed`.
    ///
    /// # Errors
    /// The app does not answer.
    pub async fn tell(&self, entry: i32, event: &str) -> zbus::Result<()> {
        let event = (entry, event, Variant::I32(0), 0_u32);
        self.0.call_method("Event", &event).await.map(drop)
    }
}
