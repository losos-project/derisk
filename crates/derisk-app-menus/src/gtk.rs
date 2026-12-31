//! The menus of GTK and `LibreOffice` windows: `org.gtk.Menus` says what is
//! in them ([`model`]) and `org.gtk.Actions` what each entry does and
//! whether it can be picked ([`action`]). [`entries`] puts the two together.

mod action;
mod entries;
mod model;

use std::collections::HashMap;

use derisk_bar::Menu;
use mcsapi_compositor::GtkMenu;
use tracing::debug;
use zbus::{Connection, Message, ObjectPath, Proxy, names::InterfaceName};

use action::{Actions, Picked};
use entries::Entries;
use model::{Added, Model};

/// A window's menus.
pub(crate) struct Gtk {
    menus: Proxy<'static>,
    model: Model,
    actions: Vec<Actions>,
    /// What each entry last shown does, by its ID.
    picks: HashMap<String, Picked>,
    /// The actions that say that a menu is open.
    opened: Vec<String>,
}

impl Gtk {
    /// The interface that says what is in the menus.
    pub(crate) const MENUS: &str = "org.gtk.Menus";
    /// How many times in a row a menu may turn out to have more inside.
    const ROUNDS: usize = 16;
    /// How many menus are filled in as the one around them opens.
    const INSIDE: usize = 32;

    /// The menus `name` has where `menu` says.
    pub(crate) async fn at(bus: &Connection, name: &str, menu: &GtkMenu) -> zbus::Result<Self> {
        let path = menu.menu_bar.clone();
        let menus = Proxy::new_owned(bus.clone(), name.to_owned(), path, Self::MENUS).await?;
        let mut actions = Vec::new();
        for (group, path) in [("win", &menu.window), ("app", &menu.application)] {
            if let Some(path) = path {
                actions.push(Actions::at(bus, name, path, group).await?);
            }
        }
        Ok(Self {
            menus,
            model: Model::default(),
            actions,
            picks: HashMap::new(),
            opened: Vec::new(),
        })
    }

    /// Takes in what `signal` says, and says whether they changed.
    pub(crate) fn told(&mut self, signal: &Message) -> bool {
        let header = signal.header();
        let interface = header.interface().map(InterfaceName::as_str);
        let path = header.path().map(ObjectPath::as_str);
        if interface == Some(Self::MENUS) && path == Some(self.menus.path().as_str()) {
            let changes: zbus::Result<Vec<Added>> = signal.body().deserialize();
            match changes {
                Ok(changes) => self.model.change(changes),
                Err(error) => debug!("a menu that changed: {error}"),
            }
            return true;
        }
        interface == Some(Actions::INTERFACE)
            && self
                .actions
                .iter()
                .any(|actions| path == Some(actions.path()))
    }

    /// What they hold.
    pub(crate) async fn read(&mut self) -> zbus::Result<Vec<Menu>> {
        for _ in 0..Self::ROUNDS {
            let missing = self.model.missing();
            if missing.is_empty() {
                break;
            }
            let sent = self.menus.call("Start", &(missing.as_slice(),)).await?;
            self.model.take(&missing, sent);
        }
        for actions in &mut self.actions {
            actions.read().await;
        }
        let mut entries = Entries::of(&self.model, &self.actions);
        let menus = entries.menus();
        self.picks = entries.picks;
        Ok(menus)
    }

    /// Has the app fill in the menu `title`, and those inside it.
    pub(crate) async fn show(&mut self, title: &str) {
        self.close().await;
        for name in self.model.fills(title).into_iter().take(Self::INSIDE) {
            self.fill(&name, true).await;
            self.opened.push(name);
        }
    }

    async fn close(&mut self) {
        while let Some(name) = self.opened.pop() {
            self.fill(&name, false).await;
        }
    }

    /// Tells the app that the menu of the action `name` is open, or not.
    async fn fill(&self, name: &str, open: bool) {
        for actions in &self.actions {
            actions.set(name, open).await;
        }
    }

    /// Tells the app that the person picked `item`.
    pub(crate) async fn pick(&mut self, item: &str) -> zbus::Result<()> {
        if let Some(picked) = self.picks.get(item) {
            for actions in &self.actions {
                actions.activate(picked).await?;
            }
        }
        self.close().await;
        Ok(())
    }
}
