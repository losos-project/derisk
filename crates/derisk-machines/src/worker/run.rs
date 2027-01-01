//! The thread itself: it watches the machines and carries out orders.

use derisk_words::t;
use std::time::Duration;

use crossbeam_channel::{Receiver, Sender, select};

use super::{Event, Order, Unlisted, tool::machine_tool};
use crate::{Hypervisor, Machine, Manager, orders::AppList};

/// How often the list is read again when nothing has been asked of the
/// thread, so a machine started from the command line shows up.
const REFRESH: Duration = Duration::from_secs(2);

pub(super) fn run(orders: &Receiver<Order>, events: &Sender<Event>) {
    let looking = match Hypervisor::open_read_only() {
        Ok(hypervisor) => hypervisor,
        Err(error) => {
            let _ = events.send(Event::Unavailable(error.to_string()));
            return;
        }
    };
    let mut changing = Manager::default();
    let mut last: Option<Vec<Machine>> = None;
    loop {
        match looking.machines() {
            Ok(machines) => {
                let machines: Vec<Machine> = machines.collect();
                if last.as_ref() != Some(&machines) {
                    last = Some(machines.clone());
                    if events.send(Event::Machines(machines)).is_err() {
                        return;
                    }
                }
            }
            Err(error) => {
                last = None;
                if events.send(Event::Unavailable(error.to_string())).is_err() {
                    return;
                }
            }
        }
        select! {
            recv(orders) -> order => match order {
                // Its answer is a list, not something the person did.
                Ok(Order::Apps { machine, pressed }) => {
                    let apps = list_apps(&mut changing, &machine, pressed);
                    if events.send(Event::Apps { machine, apps }).is_err() {
                        return;
                    }
                }
                Ok(order) => {
                    let done = carry_out(order, &mut changing, events);
                    if events.send(Event::Done(done)).is_err() {
                        return;
                    }
                }
                Err(_) => return,
            },
            default(REFRESH) => {}
        }
    }
}

fn carry_out(
    order: Order,
    changing: &mut Manager,
    events: &Sender<Event>,
) -> Result<String, String> {
    match order {
        Order::Start(name) => changing
            .for_person()
            .and_then(|h| h.start(&name))
            .map(|()| t!("Started %{name}", name))
            .map_err(|e| e.to_string()),
        Order::ShutDown(name) => changing
            .for_person()
            .and_then(|h| h.shut_down(&name))
            .map(|()| t!("Asked %{name} to shut down", name))
            .map_err(|e| e.to_string()),
        Order::ForceOff(name) => changing
            .for_person()
            .and_then(|h| h.force_off(&name))
            .map(|()| t!("Forced %{name} off", name))
            .map_err(|e| e.to_string()),
        Order::Create(create) => {
            machine_tool(&create.args(), events)?;
            Ok(t!("Made %{name}", name = create.name))
        }
        Order::Remove(name) => {
            machine_tool(&["remove".into(), name.clone()], events)?;
            Ok(t!("Removed %{name}", name))
        }
        Order::Open { machine, app } => changing
            .for_person()
            .and_then(|h| h.open_app(&machine, &app.id))
            .map(|()| t!("Opened %{name} in %{machine}", name = app.name, machine))
            .map_err(|e| e.to_string()),
        // `run` answers it with Event::Apps before it would come here.
        Order::Apps { machine, .. } => Err(format!("listing {machine}'s apps is not an action")),
    }
}

/// The apps `machine` has.
fn list_apps(changing: &mut Manager, machine: &str, pressed: bool) -> AppList {
    let hypervisor = if pressed {
        changing.for_person().ok()
    } else {
        changing.for_desktop()
    };
    hypervisor
        .ok_or(Unlisted::Password)?
        .guest_apps(machine)
        .map_err(|_| Unlisted::Unanswered)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Error;

    #[test]
    fn showing_a_machine_asks_for_no_password_and_pressing_for_its_apps_may() {
        let mut polkit_asks = Manager::with(|| panic!("opened a connection"), || false);
        let shown = list_apps(&mut polkit_asks, "work", false);
        assert_eq!(shown, Err(Unlisted::Password));

        let mut unopened = Manager::with(|| Err(Error::Hypervisor("opened".into())), || false);
        assert!(list_apps(&mut unopened, "work", true).is_err());
    }
}
