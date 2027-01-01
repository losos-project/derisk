//! What the Machines app knows and does, whichever toolkit draws it: the
//! machines, the page shown, the form, and the orders under way.

use derisk_sys::time::Instant;

use crate::{
    Machine, NewMachine,
    setup::{self, Template},
};

#[cfg(not(target_arch = "wasm32"))]
use crate::worker::Worker;

/// How many of the program's lines the app keeps to show while it works.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const LOG_LINES: usize = 200;

/// An action that loses something, waiting for the person to say yes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Confirm {
    /// Force this machine off.
    ForceOff(String),
    /// Remove this machine and its disk.
    Remove(String),
}

/// Something the person asks a machine to do.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Act {
    /// Start it.
    Start,
    /// Ask it to shut down.
    ShutDown,
    /// Cut its power.
    ForceOff,
    /// Remove it and its disk.
    Remove,
}

/// The Machines app's state and the thread that talks to the machines' keeper.
pub struct MachinesModel {
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) worker: Worker,
    /// The machines as last read.
    pub machines: Vec<Machine>,
    /// Why the keeper cannot be reached, while it cannot.
    pub unavailable: Option<String>,
    /// The OS's own machines, which are not the person's to manage: only
    /// how far along each is.
    pub services: Vec<Machine>,
    /// The machine the person last had started, and whether it could not be.
    started: Option<(String, bool)>,
    /// The machine the person picked.
    pub selected: Option<String>,
    /// What the worker is doing for the person, while it is.
    pub busy: Option<String>,
    /// The program's lines while it works.
    pub log: Vec<String>,
    /// How the last order ended.
    pub status: Option<Result<String, String>>,
    /// A question waiting for a yes.
    pub confirm: Option<Confirm>,
    /// The new-machine form, while it is open.
    pub form: Option<NewMachine>,
    /// What machines can be made from.
    pub templates: Vec<Template>,
    looked: Option<Instant>,
    /// The machine apps open in by default, as the settings file says;
    /// empty for this computer.
    pub open_apps_in: String,
    /// Whether the person asked to see the machines outside the Machines
    /// app, as the settings file says.
    pub show: bool,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) asked: std::collections::HashMap<String, (Instant, Option<crate::orders::AppList>)>,
    /// The machine that is being started, until its app list is there, and
    /// whether its start has returned.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) pending_start: Option<(String, bool)>,
}

impl std::fmt::Debug for MachinesModel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MachinesModel")
            .field("machines", &self.machines)
            .field("busy", &self.busy)
            .finish_non_exhaustive()
    }
}

impl Default for MachinesModel {
    fn default() -> Self {
        Self::new()
    }
}

impl MachinesModel {
    /// Starts watching the machines.
    #[must_use]
    pub fn new() -> Self {
        let mut model = Self {
            #[cfg(not(target_arch = "wasm32"))]
            worker: Worker::start(),
            machines: Vec::new(),
            services: Vec::new(),
            started: None,
            #[cfg(not(target_arch = "wasm32"))]
            unavailable: None,
            #[cfg(target_arch = "wasm32")]
            unavailable: Some(
                derisk_words::t!(
                    "Machines run on the computer itself, which this demo in a \
                 browser does not have."
                )
                .into(),
            ),
            selected: None,
            busy: None,
            log: Vec::new(),
            status: None,
            confirm: None,
            form: None,
            templates: Vec::new(),
            looked: None,
            open_apps_in: String::new(),
            show: false,
            #[cfg(not(target_arch = "wasm32"))]
            asked: std::collections::HashMap::new(),
            #[cfg(not(target_arch = "wasm32"))]
            pending_start: None,
        };
        model.look();
        model
    }

    /// Reads the templates again: they change only when the OS updates, so
    /// not every frame.
    pub fn look(&mut self) {
        let dirs = setup::data_dirs();
        self.templates = setup::templates(&dirs);
        let machines = derisk_settings_model::default_path()
            .and_then(|path| derisk_settings_model::Settings::load(&path).ok())
            .map(|(settings, _)| settings.machines)
            .unwrap_or_default();
        self.open_apps_in = machines.open_apps_in;
        self.show = machines.show;
        self.looked = Some(Instant::now());
    }

    /// Looks again when it has been a while.
    pub fn look_if_stale(&mut self) {
        let stale = self
            .looked
            .is_none_or(|at| at.elapsed() >= std::time::Duration::from_secs(10));
        if stale {
            self.look();
        }
    }

    /// How soon to look again: its lines move while it works; otherwise
    /// the list changes at most as often as the worker reads it.
    #[must_use]
    pub fn refresh_after(&self) -> std::time::Duration {
        std::time::Duration::from_millis(if self.busy.is_some() { 250 } else { 1000 })
    }

    /// The machine shown: the one picked, else the first.
    #[must_use]
    pub fn shown(&self) -> Option<Machine> {
        self.selected
            .as_ref()
            .and_then(|name| self.machines.iter().find(|m| &m.name == name))
            .or_else(|| self.machines.first())
            .cloned()
    }

    /// Whether a machine can be made now: nothing else under way, a
    /// template to make it from.
    #[must_use]
    pub fn can_create(&self) -> bool {
        self.busy.is_none() && self.unavailable.is_none() && !self.templates.is_empty()
    }

    /// Whether the sidebar has anything to list: a machine, or New machine.
    #[must_use]
    pub fn has_sidebar(&self) -> bool {
        !self.machines.is_empty() || self.form.is_some() || self.can_create()
    }

    /// The machine the person last had started, and whether it failed.
    pub(crate) const fn started(&self) -> Option<&(String, bool)> {
        self.started.as_ref()
    }

    /// Notes which machine the person has started, and whether it failed.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn set_started(&mut self, started: Option<(String, bool)>) {
        self.started = started;
    }
}
