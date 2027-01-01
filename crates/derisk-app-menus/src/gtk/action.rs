//! What the entries do, over `org.gtk.Actions`.

use std::collections::HashMap;

use derisk_bar::MenuMark;
use tracing::debug;
use zbus::{Connection, OwnedVariant, Proxy, Signature, Variant};

use super::model::{Line, Model};

/// An action, as the app describes it: whether it can be used, the type of
/// its parameter, and its state, if it has one.
type Described = (bool, Signature, Vec<OwnedVariant>);
/// What an app may be told with an action, of which derisk tells nothing.
type Platform = HashMap<String, OwnedVariant>;

/// What an entry does when it is picked.
#[derive(Debug, PartialEq)]
pub(super) struct Picked {
    /// The action, with its group: `win.save`.
    name: String,
    target: Option<OwnedVariant>,
}

impl Picked {
    /// What `line` does, if it does something.
    pub(super) fn of(line: &Line) -> Option<Self> {
        let name = Model::text(line, "action")?.to_owned();
        let target = line.get("target");
        let target = target.and_then(|target| target.try_clone().ok());
        Some(Self { name, target })
    }

    /// The entry's ID: no other does the same.
    pub(super) fn id(&self) -> String {
        match &self.target {
            Some(target) => format!("{}::{}", self.name, **target),
            None => self.name.clone(),
        }
    }
}

/// The actions of a window, or of a whole app.
pub(super) struct Actions {
    proxy: Proxy<'static>,
    /// What their names start with in a menu.
    group: &'static str,
    known: HashMap<String, Described>,
}

impl Actions {
    pub(super) const INTERFACE: &str = "org.gtk.Actions";

    pub(super) async fn at(
        bus: &Connection,
        name: &str,
        path: &str,
        group: &'static str,
    ) -> zbus::Result<Self> {
        let (name, path) = (name.to_owned(), path.to_owned());
        let proxy = Proxy::new_owned(bus.clone(), name, path, Self::INTERFACE);
        Ok(Self {
            proxy: proxy.await?,
            group,
            known: HashMap::new(),
        })
    }

    /// Where they are.
    pub(super) fn path(&self) -> &str {
        self.proxy.path().as_str()
    }

    /// Asks the app for all of them. One that has none does not answer.
    pub(super) async fn read(&mut self) {
        match self.proxy.call("DescribeAll", &()).await {
            Ok((known,)) => self.known = known,
            Err(error) => debug!(group = self.group, "actions: {error}"),
        }
    }

    /// The action `name` of a menu, if it is one of these.
    fn own<'name>(&self, name: &'name str) -> Option<&'name str> {
        name.strip_prefix(self.group)?.strip_prefix('.')
    }

    /// Whether what `picked` does can be done now, and what it shows, if
    /// it sets something. `None` when it is none of these.
    pub(super) fn state(&self, picked: &Picked) -> Option<(bool, Option<MenuMark>)> {
        let (enabled, _, state) = self.known.get(self.own(&picked.name)?)?;
        let mark = match (state.first().map(|state| &**state), &picked.target) {
            (Some(state), Some(target)) => Some(MenuMark::Choice(*state == **target)),
            (Some(Variant::Bool(on)), None) => Some(MenuMark::Switch(*on)),
            _ => None,
        };
        Some((*enabled, mark))
    }

    /// Does what `picked` says, if it is one of these.
    pub(super) async fn activate(&self, picked: &Picked) -> zbus::Result<()> {
        let Some(name) = self.own(&picked.name) else {
            return Ok(());
        };
        let target: Vec<&Variant<'_>> = picked.target.iter().map(|target| &**target).collect();
        let call = (name, target, Platform::new());
        self.proxy.call_method("Activate", &call).await.map(drop)
    }

    /// Sets the action `name` of a menu, if it is one of these.
    pub(super) async fn set(&self, name: &str, on: bool) {
        if let Some(name) = self.own(name) {
            let call = (name, Variant::Bool(on), Platform::new());
            // Not every app has it, and none has to.
            let _ = self.proxy.call_method("SetState", &call).await;
        }
    }
}
