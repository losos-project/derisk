//! An app's thread: everything that runs its system's program.
//!
//! The app is drawn between every other window's frames, so nothing it does
//! there may wait. Asking for the state runs a program, and starting a
//! system waits for it to boot, so the app hands orders to this thread and
//! reads its events each frame.

use std::{
    process::{Command, Stdio},
    time::{Duration, SystemTime},
};

use crossbeam_channel::{Receiver, Sender, bounded, select};

use crate::{Act, Guest, GuestApp, State, Status, app_list::AppList};

/// What the app asks for.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Order {
    Act(Act),
    /// Open an app in a window of its own, starting the system if it is off.
    Open(String),
}

/// What the thread tells the app.
#[derive(Clone, Debug)]
pub(crate) enum Event {
    Status(Status),
    /// The program is not installed or would not run.
    Unavailable(String),
    Apps(Vec<GuestApp>),
    /// An order finished: what to say, or why it failed.
    Done(Result<String, String>),
}

/// The app's end of the thread.
pub(crate) struct Worker {
    orders: Sender<Order>,
    events: Receiver<Event>,
}

impl Worker {
    pub fn start(guest: Guest) -> Self {
        let (orders, order_rx) = bounded(16);
        let (event_tx, events) = bounded(64);
        let spawned = std::thread::Builder::new()
            .name(format!("derisk-{}", guest.name()))
            .spawn(move || Asker { guest }.run(&order_rx, &event_tx));
        if let Err(error) = spawned {
            tracing::warn!(%error, "could not start the {} app's thread", guest.name());
        }
        Self { orders, events }
    }

    /// Hands the thread an order; false when it is gone or swamped.
    pub fn send(&self, order: Order) -> bool {
        self.orders.try_send(order).is_ok()
    }

    pub fn events(&self) -> impl Iterator<Item = Event> + '_ {
        self.events.try_iter()
    }
}

/// The thread's own end: it asks one system's program.
struct Asker {
    guest: Guest,
}

impl Asker {
    /// Serves until the app is gone, which closes both channels.
    fn run(mut self, orders: &Receiver<Order>, events: &Sender<Event>) {
        let list = AppList::of(self.guest);
        let mut listed: Option<SystemTime> = None;
        loop {
            let (status, pause) = match self.status() {
                Ok(status) => {
                    self.guest = self.guest.that_runs(&status);
                    let pause = Self::pause(status.state);
                    (Event::Status(status), pause)
                }
                Err(why) => (Event::Unavailable(why), Self::pause(State::Unknown)),
            };
            if events.send(status).is_err() {
                return;
            }
            // The list is read again only when it was written again, after
            // the system's apps changed.
            if let Some(list) = &list {
                let changed = list.changed();
                if changed != listed {
                    listed = changed;
                    if events.send(Event::Apps(list.read())).is_err() {
                        return;
                    }
                }
            }
            select! {
                recv(orders) -> order => {
                    let Ok(order) = order else { return };
                    if events.send(Event::Done(self.obey(&order))).is_err() {
                        return;
                    }
                }
                default(pause) => {}
            }
        }
    }

    /// How long until the state is asked for again when nothing is ordered:
    /// a setup's progress moves every second, and a system started from an
    /// app's window or the app grid shows up soon enough.
    const fn pause(state: State) -> Duration {
        match state {
            State::SettingUp => Duration::from_millis(500),
            _ => Duration::from_secs(2),
        }
    }

    fn status(&self) -> Result<Status, String> {
        let name = self.guest.name();
        let output = Command::new(self.guest.command())
            .arg("status")
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .map_err(|error| format!("{name} app support is not part of this system ({error})."))?;
        let line = String::from_utf8_lossy(&output.stdout);
        Status::parse(&line).ok_or_else(|| format!("{name} app support gave no answer."))
    }

    fn obey(&self, order: &Order) -> Result<String, String> {
        let done = match (order, self.guest) {
            // The setup is the person's user unit, which carries on with the
            // app closed: the download alone takes minutes.
            (Order::Act(Act::SetUp), Guest::Android) => Self::ran(
                "systemctl",
                &[
                    "--user",
                    "--no-block",
                    "start",
                    "android-app-support-setup.service",
                ],
            ),
            (Order::Act(Act::SetUp), _) => Self::ran(self.guest.command(), &["setup"]),
            (Order::Act(Act::Start), _) => Self::ran(self.guest.command(), &["start"]),
            (Order::Act(Act::Stop), _) => Self::ran(self.guest.command(), &["stop"]),
            (Order::Act(Act::Choose), _) => Self::ran(self.guest.command(), &["choose"]),
            // The phone's window, and an app's, run until they close:
            // started, not waited for.
            (Order::Act(Act::Screen), Guest::Android) => self.spawn(&["phone"]),
            (Order::Act(Act::Screen), _) => self.spawn(&["screen"]),
            (Order::Open(id), Guest::Android) => self.spawn(&["run", id]),
            (Order::Open(id), _) => self.spawn(&["open", id]),
        };
        done.map(|()| match order {
            Order::Act(act) => act.done(self.guest),
            Order::Open(_) => "Opening the app".to_owned(),
        })
    }

    /// Runs `program` to its end; its last line of errors is what a failure
    /// says.
    fn ran(program: &str, args: &[&str]) -> Result<(), String> {
        let output = Command::new(program)
            .args(args)
            .stdin(Stdio::null())
            .output()
            .map_err(|error| error.to_string())?;
        if output.status.success() {
            return Ok(());
        }
        let errors = String::from_utf8_lossy(&output.stderr);
        let last = errors.lines().last().unwrap_or("it failed");
        let own = format!("{program}: ");
        Err(last.strip_prefix(&own).unwrap_or(last).to_owned())
    }

    /// Starts the system's program and leaves it running, as a transient
    /// user unit in the apps' slice, the way derisk launches any app: the
    /// window outlives this app, and nothing here has a child to reap.
    fn spawn(&self, args: &[&str]) -> Result<(), String> {
        let mut unit = vec![
            "--user",
            "--no-block",
            "--collect",
            "--quiet",
            "--slice=app.slice",
            "--property=Type=exec",
            "--",
            self.guest.command(),
        ];
        unit.extend_from_slice(args);
        Self::ran("systemd-run", &unit)
    }
}
