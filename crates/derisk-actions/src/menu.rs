//! A global (top bar) menu registry, macOS/Unity style.
//!
//! Apps register menus per window, or the host does for those that publish
//! theirs on the session bus (`derisk-app-menus`). The top bar shows the focused window's menus,
//! followed by a shell-provided "Window" menu, or with the shell's entries
//! added to the app's own Window menu when it has one. An app's first menu
//! named after it opens from the window's title instead of standing beside
//! it.

mod window;

use std::collections::{BTreeMap, BTreeSet};

pub use derisk_bar::{Menu, MenuEntry};
pub use window::{SHELL_PREFIX, is_shells, shell_action, window_menu};

use window::WINDOW;

/// Menus registered per window, and which agent connection, if any, owns
/// each window's menus.
#[derive(Clone, Debug, Default)]
pub struct GlobalMenu {
    menus: BTreeMap<u64, Vec<Menu>>,
    /// Picks from these windows' menus go back to the connection that
    /// registered them; the rest are only logged.
    owners: BTreeMap<u64, u64>,
    /// The windows whose own app sent the menus over Wayland, and is told
    /// of picks the same way.
    apps: BTreeSet<u64>,
    /// The windows whose own app has the menus on the session bus.
    on_bus: BTreeSet<u64>,
}

impl GlobalMenu {
    /// Registers (or replaces) a window's menus with no owner to tell of
    /// picks, as a headless `derisk agent` or the demo does.
    pub fn register(&mut self, window: u64, menus: Vec<Menu>) {
        self.unregister(window);
        self.menus.insert(window, menus);
    }

    /// Takes the menus a window's own app sent, in place of any others. An
    /// app without menus takes them away.
    pub fn register_app(&mut self, window: u64, menus: Vec<Menu>) {
        let shown = !menus.is_empty();
        self.unregister(window);
        if shown {
            self.menus.insert(window, menus);
            self.apps.insert(window);
        }
    }

    /// Takes the menus a window's own app has on the session bus, unless
    /// others are there: those were sent to derisk, and say more.
    pub fn register_bus(&mut self, window: u64, menus: Vec<Menu>) {
        if self.menus.contains_key(&window) && !self.is_on_bus(window) {
            return;
        }
        self.unregister(window);
        if !menus.is_empty() {
            self.menus.insert(window, menus);
            self.on_bus.insert(window);
        }
    }

    /// Whether `window`'s menus are those its app has on the session bus,
    /// which the app is told of when one opens.
    #[must_use]
    pub fn is_on_bus(&self, window: u64) -> bool {
        self.on_bus.contains(&window)
    }

    /// Registers (or replaces) a window's menus on behalf of agent
    /// connection `owner`, which is then told of picks from them.
    ///
    /// # Errors
    /// Another connection, the one returned, owns the window's menus.
    pub fn register_owned(&mut self, window: u64, owner: u64, menus: Vec<Menu>) -> Result<(), u64> {
        if let Some(&other) = self.owners.get(&window)
            && other != owner
        {
            return Err(other);
        }
        self.register(window, menus);
        self.owners.insert(window, owner);
        Ok(())
    }

    /// Forgets a window's menus and their owner.
    pub fn unregister(&mut self, window: u64) {
        self.menus.remove(&window);
        self.owners.remove(&window);
        self.apps.remove(&window);
        self.on_bus.remove(&window);
    }

    /// Forgets the menus agent connection `owner` registered, once it has
    /// closed: they described its windows as it last saw them (a browser's
    /// open tabs, say) and nobody is left to act on a pick. Returns the
    /// windows whose menus went.
    pub fn disown(&mut self, owner: u64) -> Vec<u64> {
        let windows: Vec<u64> = self
            .owners
            .iter()
            .filter(|(_, o)| **o == owner)
            .map(|(w, _)| *w)
            .collect();
        for window in &windows {
            self.unregister(*window);
        }
        windows
    }

    /// The connection that owns a window's menus, if one does.
    #[must_use]
    pub fn owner(&self, window: u64) -> Option<u64> {
        self.owners.get(&window).copied()
    }

    /// The connection to tell that `item` was picked from `window`'s menus:
    /// its owner, when `item` is an enabled item it registered there. Shell
    /// items (`derisk.`) stay the shell's, and an agent's `activate_menu`
    /// with an ID the owner never listed is not passed on as a pick.
    #[must_use]
    pub fn recipient(&self, window: u64, item: &str) -> Option<u64> {
        self.owner(window).filter(|_| self.has(window, item))
    }

    /// Whether `item` is one that `window`'s own app sent, which is then to
    /// be told of the pick.
    #[must_use]
    pub fn is_apps(&self, window: u64, item: &str) -> bool {
        self.apps.contains(&window) && self.has(window, item)
    }

    /// Whether `window`'s menus have an enabled item `item`, other than the
    /// shell's own.
    #[must_use]
    pub fn has(&self, window: u64, item: &str) -> bool {
        let mut menus = self.app_menus(window).iter();
        !item.starts_with(SHELL_PREFIX) && menus.any(|m| has_item(&m.entries, item))
    }

    /// A window's own menus, if it registered any.
    pub fn app_menus(&self, window: u64) -> &[Menu] {
        self.menus.get(&window).map_or(&[], Vec::as_slice)
    }

    /// Everything the bar shows for `window`: app menus then the Window
    /// menu. An app with a Window menu of its own, as every macOS app has,
    /// gets the shell's entries after its own in that menu rather than a
    /// second menu of the same name.
    pub fn bar(&self, window: Option<u64>) -> impl Iterator<Item = Menu> + '_ {
        window.into_iter().flat_map(|w| {
            let menus = self.app_menus(w);
            let own = menus.iter().position(|m| m.title == WINDOW);
            menus
                .iter()
                .enumerate()
                .map(move |(i, m)| {
                    let mut m = m.clone();
                    if Some(i) == own {
                        m.entries.push(MenuEntry::Separator);
                        m.entries.extend(window_menu().entries);
                    }
                    m
                })
                .chain(own.is_none().then(window_menu))
        })
    }
}

/// Whether the first of `menus` is the app's own menu, named after the app
/// or the window, as macOS names its application menu (About, Settings,
/// Hide, Quit). The bar opens that one from the window's title, which shows
/// the same name, rather than showing the name twice.
#[must_use]
pub fn named_after(menus: &[Menu], names: &[&str]) -> bool {
    menus.first().is_some_and(|m| {
        let title = m.title.trim();
        !title.is_empty()
            && title != WINDOW
            && names.iter().any(|n| n.trim().eq_ignore_ascii_case(title))
    })
}

/// Whether `entries`, submenus included, hold an enabled item `id`.
fn has_item(entries: &[MenuEntry], id: &str) -> bool {
    entries.iter().any(|entry| match entry {
        MenuEntry::Item {
            id: item, enabled, ..
        } => *enabled && item == id,
        MenuEntry::Submenu { entries, .. } => has_item(entries, id),
        MenuEntry::Separator => false,
    })
}
