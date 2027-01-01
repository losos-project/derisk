//! The Printers page: the printers this computer prints to, how each one
//! prints, what waits for it, and the printers on the network.
//!
//! CUPS owns all of it, so the page applies at once through CUPS's programs.
//! polkit asks an administrator only about which printers there are.

pub mod change;
pub mod condition;
pub mod destination;
pub mod nearby;
pub mod option;
pub mod queue;
pub mod snapshot;
pub mod state;
mod test_page;

use std::collections::HashMap;

use condition::Condition;
use option::Setting;

/// A printer CUPS has a queue for.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Printer {
    /// Its queue's name, which CUPS's programs take.
    queue: String,
    /// What people call it.
    name: String,
    /// Where it is, if somebody said.
    place: String,
    /// The address CUPS reaches it at.
    device: String,
    /// How it is.
    condition: Condition,
    /// What can be chosen about how it prints, as this person has it.
    settings: Vec<Setting>,
}

impl Printer {
    /// Its queue's name, which CUPS's programs take.
    #[must_use]
    pub const fn queue(&self) -> &str {
        self.queue.as_str()
    }

    /// What people call it.
    #[must_use]
    pub const fn name(&self) -> &str {
        self.name.as_str()
    }

    /// Where it is, if somebody said.
    #[must_use]
    pub const fn place(&self) -> &str {
        self.place.as_str()
    }

    /// How it is.
    #[must_use]
    pub const fn condition(&self) -> &Condition {
        &self.condition
    }

    /// What can be chosen about how it prints.
    #[must_use]
    pub const fn settings(&self) -> &[Setting] {
        self.settings.as_slice()
    }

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

    /// Whether somebody added the printer `lpoptions -p` prints `said` of. CUPS
    /// makes a queue for one picked in a print dialog, and removes it.
    fn added(said: &str) -> bool {
        Attributes::read(said).take("printer-is-temporary") != "true"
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
    /// which has a port on this computer.
    #[must_use]
    pub fn plugged_in(&self) -> bool {
        self.device.starts_with("ipp://127.0.0.1:")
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
mod tests;
