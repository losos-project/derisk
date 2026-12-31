//! The menus of Qt, KDE and Firefox windows, over `com.canonical.dbusmenu`.

use derisk_bar::{self as bar, MenuEntry};
use derisk_tray::{Menu, Node};
use zbus::{Connection, Message, ObjectPath, names::InterfaceName};

/// A window's menus.
pub(crate) struct Dbusmenu {
    menu: Menu,
    /// The menus there were when it was last read, by title.
    top: Vec<(i32, String)>,
    /// What the app was told is open.
    opened: Vec<i32>,
}

impl Dbusmenu {
    /// How many menus inside one are filled in as it opens.
    const INSIDE: usize = 32;

    /// The menus `name` has at `path`.
    pub(crate) async fn at(bus: &Connection, name: &str, path: &str) -> zbus::Result<Self> {
        let menu = Menu::at(bus, name, path).await?;
        menu.prepare(Menu::ROOT).await;
        Ok(Self {
            menu,
            top: Vec::new(),
            opened: Vec::new(),
        })
    }

    /// Whether `signal` says that they changed.
    pub(crate) fn told(&self, signal: &Message) -> bool {
        let header = signal.header();
        let interface = header.interface().map(InterfaceName::as_str);
        let path = header.path().map(ObjectPath::as_str);
        interface == Some(Menu::INTERFACE) && path == Some(self.menu.path())
    }

    /// What they hold.
    pub(crate) async fn read(&mut self) -> zbus::Result<Vec<bar::Menu>> {
        let root = self.menu.layout().await?;
        self.top.clear();
        let menus = root.children().filter_map(|node| {
            let id = node.id();
            let (title, entries) = match node.entry()? {
                MenuEntry::Submenu { label, entries } => (label, entries),
                // One that does something itself is a menu of itself.
                MenuEntry::Item { ref label, .. } if label.is_empty() => return None,
                entry @ MenuEntry::Item { .. } => (Self::label(&entry), vec![entry]),
                MenuEntry::Separator => return None,
            };
            self.top.push((id, title.clone()));
            Some(bar::Menu { title, entries })
        });
        Ok(menus.collect())
    }

    fn label(entry: &MenuEntry) -> String {
        match entry {
            MenuEntry::Item { label, .. } | MenuEntry::Submenu { label, .. } => label.clone(),
            MenuEntry::Separator => String::new(),
        }
    }

    /// Has the app fill in the menu `title`, and those inside it.
    pub(crate) async fn show(&mut self, title: &str) -> zbus::Result<()> {
        self.close().await;
        let named = self.top.iter().find(|(_, name)| name == title);
        let Some(top) = named.map(|(id, _)| *id) else {
            return Ok(());
        };
        self.open(top).await;
        let bar = self.menu.layout().await?;
        let mut inside: Vec<Node> = bar.children().filter(|node| node.id() == top).collect();
        while let Some(node) = inside.pop() {
            if node.id() != top {
                self.open(node.id()).await;
            }
            let room = Self::INSIDE.saturating_sub(self.opened.len() + inside.len());
            inside.extend(node.children().filter(Node::opens).take(room));
        }
        Ok(())
    }

    async fn open(&mut self, entry: i32) {
        self.menu.prepare(entry).await;
        // What Firefox fills a menu in at, and most others ignore.
        let _ = self.menu.tell(entry, "opened").await;
        self.opened.push(entry);
    }

    async fn close(&mut self) {
        while let Some(entry) = self.opened.pop() {
            let _ = self.menu.tell(entry, "closed").await;
        }
    }

    /// Tells the app that the person picked `item`.
    pub(crate) async fn pick(&mut self, item: &str) -> zbus::Result<()> {
        if let Ok(entry) = item.parse() {
            self.menu.tell(entry, "clicked").await?;
        }
        self.close().await;
        Ok(())
    }
}
