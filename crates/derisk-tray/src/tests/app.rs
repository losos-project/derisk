//! Apps with an icon in the tray, as the bus sees them.

use std::collections::HashMap;

use tokio::sync::mpsc;
use zbus::{OwnedVariant, Variant, interface, object_server::SignalEmitter};

/// An app's item. The one of an app that only has a menu, as
/// libappindicator's have, is [`MenuOnly`].
pub(super) struct Chat {
    pub(super) title: String,
    pub(super) icon: Vec<(i32, i32, Vec<u8>)>,
    pub(super) clicks: mpsc::UnboundedSender<String>,
}

#[interface(name = "org.kde.StatusNotifierItem")]
impl Chat {
    fn activate(&self, x: i32, y: i32) {
        let _ = self.clicks.send(format!("icon at {x},{y}"));
    }

    #[zbus(property(emits_changed_signal = "false"))]
    fn title(&self) -> String {
        self.title.clone()
    }

    #[zbus(property)]
    fn icon_pixmap(&self) -> Vec<(i32, i32, Vec<u8>)> {
        self.icon.clone()
    }

    #[zbus(signal)]
    pub(super) async fn new_title(emitter: &SignalEmitter<'_>) -> zbus::Result<()>;
}

pub(super) struct MenuOnly {
    pub(super) id: &'static str,
    pub(super) menu: &'static str,
}

#[interface(name = "org.kde.StatusNotifierItem")]
impl MenuOnly {
    #[zbus(property)]
    fn id(&self) -> &'static str {
        self.id
    }

    #[zbus(property)]
    fn menu(&self) -> zbus::OwnedObjectPath {
        self.menu.try_into().unwrap()
    }
}

pub(super) struct Entries {
    /// Whether the menu is another once it is about to show.
    pub(super) changes: bool,
    pub(super) label: &'static str,
    pub(super) chosen: mpsc::UnboundedSender<String>,
}

type Layout = (i32, HashMap<String, OwnedVariant>, Vec<OwnedVariant>);

#[interface(name = "com.canonical.dbusmenu")]
impl Entries {
    fn about_to_show(&self, id: i32) -> bool {
        self.changes && id == 0
    }

    fn get_layout(&self, parent: i32, depth: i32, names: Vec<String>) -> (u32, Layout) {
        let label = HashMap::from([("label", Variant::new(self.label))]);
        let open = Variant::new((7_i32, label, Vec::<Variant<'_>>::new()));
        let open = OwnedVariant::try_from(open).unwrap();
        // All of the menu, which is all the tray asks for.
        let all = (parent, depth, names.into_iter().next()) == (0, -1, None);
        let open = all.then_some(open).into_iter().collect();
        (1, (0, HashMap::new(), open))
    }

    fn event(&self, id: i32, event: &str, data: Variant<'_>, timestamp: u32) {
        let known = (data, timestamp) == (Variant::I32(0), 0);
        let _ = self.chosen.send(format!("{event} {id} {known}"));
    }
}
