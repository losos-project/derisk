//! The Printers page: the printers this computer prints to, how each one
//! prints, what waits for it, and the printers on the network.
//!
//! CUPS owns all of it, so the page applies at once and asks CUPS's own
//! programs. Which printers there are is the computer's, and [`change`]
//! has polkit ask an administrator. Which one is used by default and how it
//! prints are the person's own, and ask nobody.

pub mod change;
pub mod condition;
pub mod nearby;
pub mod option;
pub mod queue;
pub mod snapshot;
pub mod state;

use std::collections::HashMap;

use condition::Condition;
use option::Setting;

/// A printer CUPS has a queue for.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Printer {
    /// Its queue's name, which CUPS's programs take.
    pub queue: String,
    /// What people call it.
    pub name: String,
    /// Where it is, if somebody said.
    pub place: String,
    /// The address CUPS reaches it at.
    pub device: String,
    /// How it is.
    pub condition: Condition,
    /// What can be chosen about how it prints, as this person has it.
    pub settings: Vec<Setting>,
}

impl Printer {
    /// The printer of `queue`, from what `lpoptions -p` prints of it.
    #[must_use]
    pub fn read(queue: &str, said: &str) -> Self {
        let mut said = Attributes::read(said);
        let name = said.take("printer-info");
        Self {
            queue: queue.to_owned(),
            name: if name.is_empty() {
                queue.to_owned()
            } else {
                name
            },
            place: said.take("printer-location"),
            device: said.take("device-uri"),
            condition: Condition::read(
                &said.take("printer-state"),
                &said.take("printer-state-reasons"),
            ),
            settings: Vec::new(),
        }
    }

    /// The queues `lpstat -v` lists, one on a line: `device for Office:
    /// ipp://…`. A queue's name has neither a space nor a colon in it.
    pub fn queues(listed: &str) -> impl Iterator<Item = &str> {
        listed
            .lines()
            .filter_map(|line| line.strip_prefix("device for ")?.split(':').next())
    }

    /// The queue `lpstat -d` names as the default one.
    #[must_use]
    pub fn default_queue(said: &str) -> Option<String> {
        let (_, queue) = said.trim().split_once("default destination: ")?;
        Some(queue.to_owned())
    }

    /// Whether `LosOS` made the queue when the printer was plugged in, and
    /// removes it with the plug. Such a printer is in a machine of its own,
    /// reached through a socket, whose path stands for the host.
    #[must_use]
    pub fn plugged_in(&self) -> bool {
        self.device.starts_with("ipp://%2F")
    }
}

/// What `lpoptions -p` prints of a printer: `name=value` with a space
/// between, and the value in quotes when it holds a space itself.
struct Attributes(HashMap<String, String>);

impl Attributes {
    fn read(said: &str) -> Self {
        let mut all = HashMap::new();
        let mut rest = said.trim();
        while !rest.is_empty() {
            let end = rest.find(['=', ' ']).unwrap_or(rest.len());
            let (name, after) = rest.split_at(end);
            let (value, after) = after
                .strip_prefix('=')
                .map_or(("", after), Self::split_value);
            all.insert(name.to_owned(), value.to_owned());
            rest = after.trim_start();
        }
        Self(all)
    }

    /// The value `text` starts with, and what follows it. Quotes inside a
    /// quoted value are printed as they are, so it ends at the first one
    /// that another attribute follows.
    fn split_value(text: &str) -> (&str, &str) {
        let Some(quoted) = text.strip_prefix('\'') else {
            return text.split_at(text.find(' ').unwrap_or(text.len()));
        };
        let end = quoted
            .match_indices("' ")
            .map(|(at, _)| at)
            .find(|at| Self::starts_attribute(&quoted[at + 2..]))
            .unwrap_or_else(|| quoted.trim_end_matches('\'').len());
        (&quoted[..end], quoted.get(end + 1..).unwrap_or_default())
    }

    /// Whether an attribute's name is at the start of `text`.
    fn starts_attribute(text: &str) -> bool {
        let name = text.split(['=', ' ']).next().unwrap_or_default();
        name.contains('-') && name.chars().all(|c| c.is_ascii_lowercase() || c == '-')
    }

    fn take(&mut self, name: &str) -> String {
        self.0.remove(name).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_printer_is_read_from_what_lpoptions_prints() {
        let said = "copies=1 device-uri=ipp://printer.local:631/ipp/print number-up=1 \
                    printer-info='Ada's \"big\" printer' printer-is-shared=false printer-location \
                    printer-make-and-model='Laser - IPP Everywhere' printer-state=3 \
                    printer-state-reasons=none printer-type=2101332\n";
        let printer = Printer::read("Office", said);
        assert_eq!(printer.name, "Ada's \"big\" printer");
        assert_eq!(printer.place, "");
        assert_eq!(printer.device, "ipp://printer.local:631/ipp/print");
        assert_eq!(printer.condition, Condition::default());
        assert!(!printer.plugged_in());
        // Without a description it goes by its queue, and a quoted value may
        // be the last one.
        let bare = Printer::read("Attic", "printer-info printer-location='Under the roof'\n");
        assert_eq!((&*bare.name, &*bare.place), ("Attic", "Under the roof"));
    }

    #[test]
    fn queues_and_the_default_one_are_read_from_lpstat() {
        let listed = "device for Office: ipp://printer.local:631/ipp/print\n\
                      device for USB: ipp://%2Frun%2Fprinter%2Fa/printers/printer\n";
        assert!(Printer::queues(listed).eq(["Office", "USB"]));
        assert_eq!(Printer::queues("").count(), 0);
        assert_eq!(
            Printer::default_queue("system default destination: Office\n").as_deref(),
            Some("Office")
        );
        assert_eq!(
            Printer::default_queue("no system default destination\n"),
            None
        );
    }

    #[test]
    fn a_printer_in_a_machine_of_its_own_goes_with_its_plug() {
        let said = "device-uri=ipp://%2Frun%2Flosos-peripherals%2Fprinter%2Fa/printers/printer";
        assert!(Printer::read("USB", said).plugged_in());
    }
}
