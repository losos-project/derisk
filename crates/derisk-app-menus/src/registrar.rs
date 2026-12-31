//! `com.canonical.AppMenu.Registrar`, which apps look for before they
//! publish menus.
//!
//! Qt 5 and Qt 6 up to 6.8 register them here even on Wayland, by a number
//! that means nothing there, so a window's are found by its process. X11
//! apps do too, by the number the X server has for the window.

use std::collections::HashMap;

use derisk_tray::Origin;
use tokio::sync::mpsc;
use zbus::{OwnedObjectPath, fdo, interface, message::Header};

use crate::x11;

/// What an app asked of the registrar.
pub(crate) struct Asked {
    /// The app's own name on the bus, `:1.5`.
    pub(crate) name: String,
    /// The number it has for the window.
    pub(crate) window: u32,
    /// Where the window's menus are, or `None` when they go.
    pub(crate) path: Option<OwnedObjectPath>,
}

/// The registrar, as apps see it.
pub(crate) struct Registrar(pub(crate) mpsc::UnboundedSender<Asked>);

impl Registrar {
    /// The name it owns, which its interface has too.
    pub(crate) const NAME: &str = "com.canonical.AppMenu.Registrar";
    /// Where apps look for it.
    pub(crate) const PATH: &str = "/com/canonical/AppMenu/Registrar";

    fn ask(
        &self,
        header: Header<'_>,
        window: u32,
        path: Option<OwnedObjectPath>,
    ) -> fdo::Result<()> {
        let name = Some(header)
            .and_then(|header| Some(header.sender()?.to_string()))
            .ok_or_else(|| fdo::Error::AccessDenied("the call names no sender".into()))?;
        let asked = Asked { name, window, path };
        self.0
            .send(asked)
            .map_err(|_| fdo::Error::Failed("the session has ended".into()))
    }
}

#[interface(name = "com.canonical.AppMenu.Registrar")]
impl Registrar {
    /// The caller's window has its menus at `menu`.
    fn register_window(
        &self,
        #[zbus(header)] header: Header<'_>,
        window: u32,
        menu: OwnedObjectPath,
    ) -> fdo::Result<()> {
        self.ask(header, window, Some(menu))
    }

    /// The caller's window has no menus any more.
    fn unregister_window(
        &self,
        #[zbus(header)] header: Header<'_>,
        window: u32,
    ) -> fdo::Result<()> {
        self.ask(header, window, None)
    }
}

/// Menus an app registered.
struct Registration {
    asked: Asked,
    origin: Origin,
}

/// Those there are.
#[derive(Default)]
pub(crate) struct Registered(Vec<Registration>);

impl Registered {
    /// How many there may be of all apps.
    const MOST: usize = 1024;

    /// Takes in what the app `origin` asked.
    pub(crate) fn take(&mut self, asked: Asked, origin: Origin) {
        self.0
            .retain(|had| (&had.asked.name, had.asked.window) != (&asked.name, asked.window));
        if asked.path.is_some() && self.0.len() < Self::MOST {
            self.0.push(Registration { asked, origin });
        }
    }

    /// Forgets the app that had `name`, which left the bus.
    pub(crate) fn left(&mut self, name: &str) {
        self.0.retain(|had| had.asked.name != name);
    }

    /// The name and path of the menus of `process`'s window that is the
    /// `nth` it opened: an app registers them in that order. Windows with
    /// none of their own, such as dialogs, have the last.
    pub(crate) fn of(&self, process: u32, nth: usize) -> Option<(&str, &str)> {
        self.nth(nth, |had| had.origin.owns(process))
    }

    /// The same for an X11 app's window with the app ID `app`. Its number
    /// is the X server's, which knows `windows`.
    pub(crate) fn of_x11(
        &self,
        windows: &HashMap<u32, x11::Window>,
        app: &str,
        nth: usize,
    ) -> Option<(&str, &str)> {
        self.nth(nth, |had| {
            let window = windows.get(&had.asked.window);
            window.is_some_and(|window| window.class == app && had.origin.owns(window.process))
        })
    }

    fn nth(&self, nth: usize, own: impl Fn(&Registration) -> bool) -> Option<(&str, &str)> {
        let own = || self.0.iter().filter(|had| own(had));
        let had = own().nth(nth).or_else(|| own().last())?;
        Some((&had.asked.name, had.asked.path.as_ref()?.as_str()))
    }

    /// The numbers apps have for their windows.
    pub(crate) fn windows(&self) -> Vec<u32> {
        self.0.iter().map(|had| had.asked.window).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked(window: u32, path: Option<&str>) -> Asked {
        Asked {
            name: ":1.5".into(),
            window,
            path: path.map(|path| path.try_into().unwrap()),
        }
    }

    #[test]
    fn windows_get_the_menus_registered_in_their_order() {
        let own = std::process::id();
        let mut registered = Registered::default();
        assert_eq!(registered.of(own, 0), None);
        for (window, path) in [(3, "/MenuBar/1"), (8, "/MenuBar/2")] {
            registered.take(asked(window, Some(path)), Origin::of(Some(own)));
        }
        assert_eq!(registered.of(own, 0), Some((":1.5", "/MenuBar/1")));
        assert_eq!(registered.of(own, 1), Some((":1.5", "/MenuBar/2")));
        assert_eq!(registered.of(own, 2), Some((":1.5", "/MenuBar/2")));
        // An X11 app's window is in another process than the app.
        let window = |process, class: &str| x11::Window {
            process,
            class: class.into(),
        };
        let windows = [(3, window(1, "mail")), (8, window(own, "mail"))].into();
        let menus = registered.of_x11(&windows, "mail", 0);
        assert_eq!(menus, Some((":1.5", "/MenuBar/2")));
        assert_eq!(registered.of_x11(&windows, "chat", 0), None);
        // Nobody else's window has them.
        assert_eq!(registered.of(1, 0), None);

        registered.take(asked(3, None), Origin::of(Some(own)));
        assert_eq!(registered.of(own, 0), Some((":1.5", "/MenuBar/2")));
        registered.left(":1.5");
        assert_eq!(registered.of(own, 0), None);
    }
}
