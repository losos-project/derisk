//! The window's menus, in the desktop's top bar. Without one there are only
//! the keys: the window has no room but for the grid.

use alacritty_terminal::term::TermMode;
use derisk_words::t;
use mcsapi_global_menu::{Connection, Entry, Item, Menu};
use winit::event_loop::EventLoopProxy;

use super::{App, Wake, act::Act};

/// The place for them, and what is shown there.
pub(super) struct Menus {
    connection: Connection,
    shown: Vec<Menu>,
}

/// What decides which items can be picked.
#[derive(Clone, Copy)]
struct Now {
    selected: bool,
    /// Whether a program fills the window, with nothing to scroll back to.
    full_screen: bool,
}

impl Act {
    const fn edit() -> [Self; 3] {
        [Self::Copy, Self::Paste, Self::PasteSelected]
    }

    const fn size() -> [Self; 3] {
        [Self::Larger, Self::Smaller, Self::NormalSize]
    }

    const fn scrolling() -> [Self; 4] {
        [Self::PageUp, Self::PageDown, Self::Top, Self::Bottom]
    }

    /// What the person reads, and the keys. The desktop knows the item by
    /// the first as well.
    fn words(self) -> [&'static str; 2] {
        match self {
            Self::Copy => [t!("Copy"), "Ctrl+Shift+C"],
            Self::Paste => [t!("Paste"), "Ctrl+Shift+V"],
            Self::PasteSelected => [t!("Paste selection"), "Shift+Insert"],
            Self::Larger => [t!("Larger text"), "Ctrl++"],
            Self::Smaller => [t!("Smaller text"), "Ctrl+-"],
            Self::NormalSize => [t!("Normal size"), "Ctrl+0"],
            Self::PageUp => [t!("Page up"), "Shift+Page Up"],
            Self::PageDown => [t!("Page down"), "Shift+Page Down"],
            Self::Top => [t!("Top"), "Shift+Home"],
            Self::Bottom => [t!("Bottom"), "Shift+End"],
        }
    }

    /// What the item `id` does.
    fn of_item(id: &str) -> Option<Self> {
        let all = Self::edit().into_iter().chain(Self::size());
        let mut all = all.chain(Self::scrolling());
        all.find(|act| act.words()[0] == id)
    }
}

impl Now {
    fn item(self, act: Act) -> Entry {
        let [label, keys] = act.words();
        let disabled = match act {
            Act::Copy => !self.selected,
            Act::PageUp | Act::PageDown | Act::Top | Act::Bottom => self.full_screen,
            _ => false,
        };
        Entry::Item(Item {
            id: label.to_owned(),
            label: label.to_owned(),
            shortcut: Some(keys.to_owned()),
            disabled,
            checked: None,
        })
    }

    fn menus(self) -> Vec<Menu> {
        let items =
            |acts: &[Act]| -> Vec<Entry> { acts.iter().map(|act| self.item(*act)).collect() };
        let mut view = items(&Act::size());
        view.push(Entry::Separator);
        view.extend(items(&Act::scrolling()));
        let menus = [(t!("Edit"), items(&Act::edit())), (t!("View"), view)];
        menus
            .map(|(label, entries)| Menu {
                label: label.to_owned(),
                entries,
            })
            .into()
    }
}

impl App<'_> {
    /// Looks for the desktop's place for menus. What is picked there comes
    /// back through `wake`.
    pub(crate) fn reach_menus(&mut self, wake: EventLoopProxy<Wake>) {
        let connection = Connection::open(move |item| {
            // It fails once the window is closing.
            let _ = wake.send_event(Wake::Picked(item));
        });
        match connection {
            Ok(connection) => {
                self.menus = Some(Menus {
                    connection,
                    shown: Vec::new(),
                });
            }
            Err(error) => tracing::debug!("no menus: {error}"),
        }
    }

    /// Shows the menus as they are now, if they changed.
    pub(super) fn show_menus(&mut self) {
        let selection = self.term.selection.as_ref();
        let now = Now {
            selected: selection.is_some_and(|selection| !selection.is_empty()),
            full_screen: self.term.mode().contains(TermMode::ALT_SCREEN),
        };
        let Some(menus) = &mut self.menus else {
            return;
        };
        let wanted = now.menus();
        if wanted == menus.shown {
            return;
        }
        if let Err(error) = menus.connection.show(&wanted) {
            tracing::debug!("no menus: {error}");
            self.menus = None;
            return;
        }
        menus.shown = wanted;
    }

    pub(super) fn picked(&mut self, item: &str) {
        if let Some(act) = Act::of_item(item) {
            self.carry_out(act);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn items_follow_the_window_and_are_known_when_picked() {
        let idle = Now {
            selected: false,
            full_screen: false,
        };
        let menus = idle.menus();
        assert!(!menus[0].offers("Copy") && menus[0].offers("Paste"));
        assert!(menus[1].offers("Page up"));
        let busy = Now {
            selected: true,
            full_screen: true,
        };
        let menus = busy.menus();
        assert!(menus[0].offers("Copy") && !menus[1].offers("Page up"));
        assert_eq!(Act::of_item("Larger text"), Some(Act::Larger));
        assert_eq!(Act::of_item("unknown"), None);
    }
}
