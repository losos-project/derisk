//! `org.kde.StatusNotifierWatcher`, where apps register their icons.

use std::sync::{Arc, Mutex, PoisonError};

use tokio::sync::mpsc;
use tracing::debug;
use zbus::{fdo, interface, message::Header, object_server::SignalEmitter};

/// Where an item is on the bus.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(super) struct Address {
    /// Its app's name there.
    pub(super) name: String,
    /// The object's path.
    pub(super) path: String,
}

impl Address {
    /// The path of an item that says none.
    const PATH: &str = "/StatusNotifierItem";

    /// What `service`, as an app registers it, stands for: a path of the
    /// `sender`'s own, as libappindicator sends, or a name, with or without a
    /// path after it.
    fn of(service: &str, sender: &str) -> Self {
        let (name, path) = match service.find('/') {
            Some(0) => (sender, service),
            Some(at) => service.split_at(at),
            None => (service, Self::PATH),
        };
        Self {
            name: name.to_owned(),
            path: path.to_owned(),
        }
    }

    /// Its ID in the tray, and what it is called in the watcher's list.
    pub(super) fn id(&self) -> String {
        format!("{}{}", self.name, self.path)
    }
}

/// The items there are, by ID.
#[derive(Clone, Default)]
pub(super) struct Known(Arc<Mutex<Vec<String>>>);

impl Known {
    fn change<T>(&self, change: impl FnOnce(&mut Vec<String>) -> T) -> T {
        change(&mut self.0.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// Adds `id`; `false` when it was there.
    pub(super) fn add(&self, id: String) -> bool {
        self.change(|ids| {
            let new = !ids.contains(&id);
            ids.extend(new.then_some(id));
            new
        })
    }

    /// Takes `id` off.
    pub(super) fn remove(&self, id: &str) {
        self.change(|ids| ids.retain(|other| other != id));
    }
}

/// The watcher, as apps see it.
pub(super) struct Watcher {
    known: Known,
    came: mpsc::UnboundedSender<Address>,
    hosted: bool,
    version: i32,
}

impl Watcher {
    /// The name a watcher owns, which its interface has too.
    pub(super) const NAME: &str = "org.kde.StatusNotifierWatcher";
    /// Where apps look for it.
    pub(super) const PATH: &str = "/StatusNotifierWatcher";

    /// A watcher that lists `known` and sends each item that registers to
    /// `came`.
    pub(super) fn new(known: Known, came: mpsc::UnboundedSender<Address>) -> Self {
        Self {
            known,
            came,
            hosted: true,
            version: 0,
        }
    }
}

#[interface(name = "org.kde.StatusNotifierWatcher")]
impl Watcher {
    /// Shows the caller's item in the tray.
    fn register_status_notifier_item(
        &self,
        #[zbus(header)] header: Header<'_>,
        service: &str,
    ) -> fdo::Result<()> {
        let sender = Some(header)
            .and_then(|header| Some(header.sender()?.to_owned()))
            .ok_or_else(|| fdo::Error::AccessDenied("the call names no sender".into()))?;
        self.came
            .send(Address::of(service, &sender))
            .map_err(|_| fdo::Error::Failed("the session has ended".into()))
    }

    /// Another host shows the items too, which it hears of as apps do.
    fn register_status_notifier_host(&self, service: &str) {
        debug!(service, version = self.version, "another tray host");
    }

    /// The items there are.
    #[zbus(property)]
    fn registered_status_notifier_items(&self) -> Vec<String> {
        self.known.change(|ids| ids.clone())
    }

    /// Whether anything shows them. Apps make no icon, or keep their window
    /// open, when nothing does.
    #[zbus(property)]
    fn is_status_notifier_host_registered(&self) -> bool {
        self.hosted
    }

    /// The version of the protocol.
    #[zbus(property)]
    fn protocol_version(&self) -> i32 {
        self.version
    }

    /// An item came.
    #[zbus(signal)]
    pub(super) async fn status_notifier_item_registered(
        emitter: &SignalEmitter<'_>,
        service: &str,
    ) -> zbus::Result<()>;

    /// An item went.
    #[zbus(signal)]
    pub(super) async fn status_notifier_item_unregistered(
        emitter: &SignalEmitter<'_>,
        service: &str,
    ) -> zbus::Result<()>;

    /// A host came.
    #[zbus(signal)]
    pub(super) async fn status_notifier_host_registered(
        emitter: &SignalEmitter<'_>,
    ) -> zbus::Result<()>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apps_name_their_items_in_three_ways() {
        let id = |service| Address::of(service, ":1.7").id();
        let ayatana = "/org/ayatana/NotificationItem/losos";
        assert_eq!(id(ayatana), format!(":1.7{ayatana}"));
        assert_eq!(id(":1.8"), ":1.8/StatusNotifierItem");
        let qt = "org.kde.StatusNotifierItem-2-1";
        assert_eq!(id(qt), format!("{qt}/StatusNotifierItem"));
        assert_eq!(id("org.example.App/Tray"), "org.example.App/Tray");
    }
}
