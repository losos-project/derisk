//! The model's dealings with its thread: orders out, events in.

use crate::{Machine, MachinesModel, model::Act};

#[cfg(not(target_arch = "wasm32"))]
use crate::{
    GuestApp, State,
    worker::{Create, Event, Order, Unlisted},
};
#[cfg(not(target_arch = "wasm32"))]
use derisk_sys::time::Instant;
#[cfg(not(target_arch = "wasm32"))]
use derisk_words::t;

/// A machine's answer to which apps it has.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type AppList = Result<Vec<GuestApp>, Unlisted>;

/// What a running machine says of its apps, as the page needs it.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Debug)]
pub enum Apps {
    /// The machine is not running.
    NotRunning,
    /// Asked, no answer yet (or the machine is still booting).
    Asking,
    /// Asking takes an administrator's password, which waits until the
    /// person presses for it ([`MachinesModel::list_apps`]).
    Password,
    /// It has none to show.
    Empty,
    /// The apps it can open.
    Some(Vec<GuestApp>),
}

#[cfg(not(target_arch = "wasm32"))]
impl MachinesModel {
    /// Takes in what the thread has said since the last call.
    pub fn receive(&mut self) {
        let events: Vec<Event> = self.worker.events().collect();
        for event in events {
            match event {
                Event::Machines(machines) => {
                    self.unavailable = None;
                    let (services, machines): (Vec<_>, Vec<_>) =
                        machines.into_iter().partition(|m| m.service);
                    self.services = services;
                    if let Some(name) = &self.selected
                        && machines.iter().all(|m| &m.name != name)
                    {
                        self.selected = None;
                    }
                    self.machines = machines;
                }
                Event::Unavailable(why) => self.unavailable = Some(why),
                Event::Line(line) => {
                    if self.log.len() == crate::model::LOG_LINES {
                        self.log.remove(0);
                    }
                    self.log.push(line);
                }
                Event::Done(done) => {
                    self.busy = None;
                    self.note_started(done.is_err());
                    self.status = Some(done);
                    self.look();
                }
                Event::Apps { machine, apps } => {
                    if let Some(entry) = self.asked.get_mut(&machine) {
                        entry.1 = Some(apps);
                    }
                }
            }
        }
        // A stopped machine's list may be different when it starts again
        // (the person installed something in it).
        let machines = &self.machines;
        self.asked.retain(|name, _| {
            machines
                .iter()
                .any(|m| &m.name == name && m.state.is_active())
        });
    }

    fn order(&mut self, doing: String, order: Order) {
        if self.worker.send(order) {
            self.busy = Some(doing);
            self.status = None;
            self.log.clear();
        } else {
            self.status = Some(Err(t!("The machines thread is not answering").into()));
        }
    }

    /// Does `act` to `machine`.
    pub fn act(&mut self, act: Act, machine: &Machine) {
        let name = machine.name.clone();
        self.started = (act == Act::Start).then(|| (name.clone(), false));
        let (doing, order) = match act {
            Act::Start => (t!("Starting %{name}", name), Order::Start(name)),
            Act::ShutDown => (t!("Shutting %{name} down", name), Order::ShutDown(name)),
            Act::ForceOff => (t!("Forcing %{name} off", name), Order::ForceOff(name)),
            Act::Remove => (t!("Removing %{name}", name), Order::Remove(name)),
        };
        self.order(doing, order);
    }

    /// Makes the machine the open form describes, and closes the form.
    pub fn create(&mut self) {
        let Some(form) = self.form.take() else {
            return;
        };
        let Some(template) = self.templates.get(form.template) else {
            return;
        };
        let image = template.path.clone();
        self.selected = Some(form.name.clone());
        self.order(
            t!("Making %{name}", name = form.name),
            Order::Create(Create {
                name: form.name,
                image,
                label: form.label,
                memory_mib: form.memory_mib,
                cpus: form.cpus,
                disk_gib: form.disk_gib,
            }),
        );
    }

    /// Opens `app` in `machine`, starting it first if it is off.
    pub fn open_app(&mut self, machine: &str, app: GuestApp) {
        self.started = Some((machine.to_owned(), false));
        self.order(
            t!("Opening %{name} in %{machine}", name = app.name, machine),
            Order::Open {
                machine: machine.to_owned(),
                app,
            },
        );
    }

    /// Lists `machine`'s apps for the person who pressed for them, with an
    /// administrator's password if it takes one.
    pub fn list_apps(&mut self, machine: &str) {
        self.ask_apps(machine, true);
    }

    fn ask_apps(&mut self, machine: &str, pressed: bool) {
        let machine = machine.to_owned();
        if self.worker.send(Order::Apps {
            machine: machine.clone(),
            pressed,
        }) {
            self.asked.insert(machine, (Instant::now(), None));
        }
    }

    /// The running machine's apps. A machine is asked for its list once it
    /// runs; one that does not answer (it is still booting) is asked again
    /// a little later.
    pub fn apps_of(&mut self, machine: &Machine) -> Apps {
        if machine.state != State::Running {
            return Apps::NotRunning;
        }
        let stale = |asked: &Instant, answer: &Option<AppList>| match answer {
            Some(Err(Unlisted::Unanswered)) => asked.elapsed() >= std::time::Duration::from_secs(5),
            _ => false,
        };
        let ask = self
            .asked
            .get(&machine.name)
            .is_none_or(|(asked, answer)| stale(asked, answer));
        if ask {
            self.ask_apps(&machine.name, false);
        }
        match self.asked.get(&machine.name).and_then(|(_, a)| a.as_ref()) {
            None | Some(Err(Unlisted::Unanswered)) => Apps::Asking,
            Some(Err(Unlisted::Password)) => Apps::Password,
            Some(Ok(apps)) if apps.is_empty() => Apps::Empty,
            Some(Ok(apps)) => Apps::Some(apps.clone()),
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl MachinesModel {
    /// Takes in what the thread has said: nothing in a browser.
    pub fn receive(&mut self) {}

    /// Does `act` to `machine`: nothing in a browser.
    pub fn act(&mut self, act: Act, machine: &Machine) {
        let _ = (act, machine);
    }

    /// Makes the machine the form describes: nothing in a browser.
    pub fn create(&mut self) {
        self.form = None;
    }
}
