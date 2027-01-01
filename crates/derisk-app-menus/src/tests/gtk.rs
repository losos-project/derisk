//! Apps whose menus are an `org.gtk.Menus`.

use std::collections::{BTreeSet, HashMap};

use derisk_bar::{MenuEntry, MenuMark};
use mcsapi_compositor::{BusMenu, GtkMenu};
use tokio::sync::mpsc;
use zbus::{OwnedVariant, Signature, Variant, interface, object_server::SignalEmitter};

use super::Desk;
use crate::Order;

const BAR: &str = "/org/app/menus/menubar";
const WINDOW: &str = "/org/app/window/1";

type Line = HashMap<&'static str, Variant<'static>>;
type List = (u32, u32, Vec<Line>);
type Change = (u32, u32, u32, u32, Vec<Line>);
type Platform = HashMap<String, OwnedVariant>;

/// The lines of a menu bar: File, with Save and Wrap in one section and an
/// alignment in another.
struct Menus(Vec<List>);

impl Menus {
    fn line(props: &[(&'static str, &'static str)]) -> Line {
        let props = props.iter();
        props
            .map(|(name, text)| (*name, Variant::new(*text)))
            .collect()
    }

    fn lead(mut line: Line, name: &'static str, to: (u32, u32)) -> Line {
        line.insert(name, Variant::new(to));
        line
    }

    fn all() -> Self {
        let file = Self::line(&[("label", "_File"), ("submenu-action", "win.fill")]);
        let file = Self::lead(file, ":submenu", (1, 0));
        let sections = [(1, 1), (1, 2), (1, 0)];
        let sections = sections.map(|to| Self::lead(Line::new(), ":section", to));
        let save = [("label", "_Save"), ("action", "win.save")];
        let save = Self::line(&[save[0], save[1], ("accel", "<Primary>s")]);
        let wrap = Self::line(&[("label", "Wrap"), ("action", "win.wrap")]);
        let mut left = Self::line(&[("label", "Left"), ("action", "win.align")]);
        left.insert("target", Variant::new("left"));
        let gone = [("label", "Gone"), ("action", "app.gone")];
        let gone = Self::line(&[gone[0], gone[1], ("hidden-when", "action-missing")]);
        Self(vec![
            (0, 0, vec![file]),
            // The last of the sections is the menu itself.
            (1, 0, sections.into()),
            (1, 1, vec![save, wrap]),
            (1, 2, vec![left, gone]),
        ])
    }
}

#[interface(name = "org.gtk.Menus")]
impl Menus {
    /// Nobody asks for a group twice.
    fn start(&mut self, groups: Vec<u32>) -> Vec<List> {
        let asked: BTreeSet<u32> = groups.into_iter().collect();
        let lists = std::mem::take(&mut self.0).into_iter();
        let (sent, left) = lists.partition(|(group, ..)| asked.contains(group));
        self.0 = left;
        sent
    }

    #[zbus(signal)]
    async fn changed(emitter: &SignalEmitter<'_>, changes: Vec<Change>) -> zbus::Result<()>;
}

/// The window's actions.
struct Actions {
    /// Whether there is something to save.
    changed: bool,
    told: mpsc::UnboundedSender<String>,
}

#[interface(name = "org.gtk.Actions")]
impl Actions {
    fn describe_all(&self) -> HashMap<&'static str, (bool, Signature, Vec<Variant<'static>>)> {
        let text = || Signature::try_from("s").unwrap();
        let none = || Signature::try_from("").unwrap();
        HashMap::from([
            ("save", (self.changed, none(), vec![])),
            ("wrap", (true, none(), vec![Variant::new(true)])),
            ("align", (true, text(), vec![Variant::new("left")])),
        ])
    }

    fn activate(&self, name: &str, target: Vec<Variant<'_>>, platform: Platform) {
        let target: String = target
            .into_iter()
            .map(|target| target.to_string())
            .collect();
        let platform = platform.into_keys().count();
        let _ = self
            .told
            .send(format!("activate {name} {target} {platform}"));
    }

    fn set_state(&self, name: &str, state: Variant<'_>, platform: Platform) {
        let state = bool::try_from(state).unwrap();
        let platform = platform.into_keys().count();
        let _ = self.told.send(format!("set {name} {state} {platform}"));
    }
}

#[tokio::test]
async fn a_gtk_window_has_its_menus_with_what_its_actions_say() {
    let Some(mut desk) = Desk::start() else {
        eprintln!("skipped: dbus-daemon did not start");
        return;
    };
    let (told, mut telling) = mpsc::unbounded_channel();
    let actions = Actions {
        changed: false,
        told,
    };
    let app = desk.bus.builder().serve_at(BAR, Menus::all());
    let app = app.serve_at(WINDOW, actions).build();
    let app = app.await.unwrap();
    let menu = Some(BusMenu::Gtk(GtkMenu {
        service: app.unique_name().unwrap().to_string(),
        menu_bar: BAR.into(),
        window: Some(WINDOW.into()),
        application: None,
    }));
    desk.open(4);
    desk.tell(Order::Named { window: 4, menu });

    let menus = desk.changed(4).await;
    let item = |id: &str, label: &str, shortcut: Option<&str>, enabled, mark| MenuEntry::Item {
        id: id.into(),
        label: label.into(),
        shortcut: shortcut.map(str::to_owned),
        enabled,
        mark,
    };
    let left = item(
        "win.align::\"left\"",
        "Left",
        None,
        true,
        Some(MenuMark::Choice(true)),
    );
    let entries = Desk::entries(&menus, "File");
    let shown = [
        item("win.save", "Save", Some("Ctrl+S"), false, None),
        item("win.wrap", "Wrap", None, true, Some(MenuMark::Switch(true))),
        MenuEntry::Separator,
        left.clone(),
    ];
    // What leads back to itself ends somewhere.
    assert_eq!(entries[..4], shown);
    assert!(entries.len() <= crate::room::Room::MOST);

    desk.show(4, "File").await;
    let MenuEntry::Item { id, .. } = left else {
        unreachable!()
    };
    desk.pick(4, &id);
    let heard = [
        telling.recv().await,
        telling.recv().await,
        telling.recv().await,
    ];
    let heard = heard.map(Option::unwrap);
    let wanted = [
        "set fill true 0",
        "activate align \"left\" 0",
        "set fill false 0",
    ];
    assert_eq!(heard, wanted);

    let object = app.object_server().interface::<_, Menus>(BAR);
    let object = object.await.unwrap();
    let print = Menus::line(&[("label", "Print"), ("action", "win.print")]);
    let changes = vec![(1, 0, 1, 2, Vec::new()), (1, 1, 0, 2, vec![print])];
    Menus::changed(object.signal_emitter(), changes)
        .await
        .unwrap();
    let menus = desk.changed(4).await;
    let print = item("win.print", "Print", None, false, None);
    assert_eq!(Desk::entries(&menus, "File"), [print]);
}
