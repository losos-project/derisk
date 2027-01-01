//! What a person does on the page, and the programs that do it.

use derisk_words::t;

use super::{Printer, nearby::Nearby, option::Setting, queue::Job};
use crate::admin::Program;

/// Something a person has done to a printer or its queue.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Change {
    /// Prints to a printer from now on, by default too if `first`.
    Add {
        /// The printer.
        printer: Nearby,
        /// What its queue is called.
        queue: String,
        /// Whether nothing was printed to by default until now.
        first: bool,
    },
    /// Prints to it no more.
    Remove(Printer),
    /// Prints to it unless another one is picked.
    UseByDefault(Printer),
    /// Has the queue of the name print with a setting at a value.
    Choose(String, Setting, usize),
    /// Prints a page that shows what the printer can do.
    Test(Printer),
    /// Goes on printing after a stop.
    Resume(Printer),
    /// Takes a document out of the queue.
    Cancel(Job),
}

impl Change {
    /// One page with colours, greys and thin lines. It has no text, which
    /// would need a font on the computer.
    const PAGE: &[u8] = include_bytes!("../../data/test-page.pdf");

    /// The service that changes the computer's printers, once polkit allows
    /// it. NixOS and most distributions have it beside CUPS.
    const MECHANISM: [&str; 7] = [
        "busctl",
        "--system",
        // An administrator may have to type a password first.
        "--timeout=300",
        "--",
        "call",
        "org.opensuse.CupsPkHelper.Mechanism",
        "/",
    ];

    /// Adds `printer` to `printers`.
    #[must_use]
    pub fn add(printer: Nearby, printers: &[Printer], first: bool) -> Self {
        let plain = |c: char| if c.is_ascii_alphanumeric() { c } else { ' ' };
        let name: String = printer.name.chars().map(plain).collect();
        let mut name = name.split_whitespace().collect::<Vec<_>>().join("_");
        if name.is_empty() {
            "Printer".clone_into(&mut name);
        }
        let taken = |queue: &String| printers.iter().any(|known| known.queue == *queue);
        let others = (2..).map(|number| format!("{name}_{number}"));
        let queue = std::iter::once(name.clone())
            .chain(others)
            .find(|queue| !taken(queue));
        Self::Add {
            queue: queue.unwrap_or(name),
            printer,
            first,
        }
    }

    /// What the page says while it is made, if it takes a while.
    #[must_use]
    pub fn label(&self) -> Option<String> {
        match self {
            Self::Add { printer, .. } => Some(t!("Adding %{name}", name = printer.name)),
            Self::Remove(printer) => Some(t!("Removing %{name}", name = printer.name)),
            _ => None,
        }
    }

    /// Makes it, or says why not.
    pub(super) fn make(&self) -> Result<(), String> {
        match self {
            Self::Add {
                printer,
                queue,
                first,
            } => {
                Self::connect(printer, queue)?;
                // CUPS makes a queue that is stopped.
                Self::ask("PrinterSetEnabled", "sb", &[queue, "true"])?;
                Self::ask("PrinterSetAcceptJobs", "sbs", &[queue, "true", ""])?;
                if *first {
                    Self::spool(&["lpoptions", "-d", queue])?;
                }
                Ok(())
            }
            Self::Remove(printer) => {
                Self::ask("PrinterDelete", "s", &[&printer.queue])?;
                // How this person printed on it stays behind otherwise.
                Self::spool(&["lpoptions", "-x", &printer.queue])
            }
            Self::UseByDefault(printer) => Self::spool(&["lpoptions", "-d", &printer.queue]),
            Self::Choose(queue, setting, choice) => {
                let Some(choice) = setting.choices.get(*choice) else {
                    return Ok(());
                };
                let option = format!("{}={}", setting.keyword, choice.value);
                Self::spool(&["lpoptions", "-p", queue, "-o", &option])
            }
            Self::Test(printer) => {
                let argv = ["lp", "-d", &printer.queue, "-t", t!("Test page"), "-"];
                Program::english(&argv, Self::PAGE).map(drop)
            }
            Self::Resume(printer) => {
                Self::ask("PrinterSetEnabled", "sb", &[&printer.queue, "true"])
            }
            Self::Cancel(job) if job.mine() => Self::spool(&["cancel", &job.id]),
            Self::Cancel(job) => Self::ask("JobCancelPurge", "ib", &[job.number(), "false"]),
        }
    }

    /// Makes `queue` print to `printer` at the first address that answers.
    fn connect(printer: &Nearby, queue: &str) -> Result<(), String> {
        let mut made = Ok(());
        for address in &printer.addresses {
            // "everywhere" has CUPS ask the printer what it can do.
            let values = [queue, address, "everywhere", &printer.name, &printer.place];
            made = Self::ask("PrinterAdd", "sssss", &values);
            if made.is_ok() {
                break;
            }
        }
        made
    }

    /// Asks the service that changes the computer's printers.
    fn ask(method: &str, types: &str, values: &[&str]) -> Result<(), String> {
        let mut argv = Self::MECHANISM.to_vec();
        argv.extend([Self::MECHANISM[5], method, types]);
        argv.extend(values);
        Self::answer(&Program::english(&argv, &[])?)
    }

    /// What the service answers: `s ""`, or what CUPS says went wrong.
    fn answer(said: &str) -> Result<(), String> {
        let wrong = said.trim().strip_prefix("s ").unwrap_or_default();
        match wrong.trim_matches('"') {
            "" => Ok(()),
            "server-error-device-error" => Err(t!("The printer does not answer.").into()),
            wrong => Err(wrong.to_owned()),
        }
    }

    fn spool(argv: &[&str]) -> Result<(), String> {
        Program::english(argv, &[]).map(drop)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_queue_is_named_after_its_printer_and_like_no_other() {
        let queue = |name: &str, known: &[&str]| {
            let printers: Vec<Printer> = known.iter().map(|q| Printer::read(q, "")).collect();
            let printer = Nearby {
                name: name.into(),
                ..Nearby::default()
            };
            match Change::add(printer, &printers, false) {
                Change::Add { queue, .. } => queue,
                _ => unreachable!(),
            }
        };
        assert_eq!(queue("Office (2nd floor)", &[]), "Office_2nd_floor");
        assert_eq!(queue("Office", &["Office", "Office_2"]), "Office_3");
        assert_eq!(queue("打印机", &[]), "Printer");
    }

    #[test]
    fn the_service_says_what_went_wrong() {
        assert_eq!(Change::answer("s \"\"\n"), Ok(()));
        let silent = Change::answer("s \"server-error-device-error\"\n");
        assert_eq!(silent, Err("The printer does not answer.".into()));
        let missing = Change::answer("s \"client-error-not-found\"\n");
        assert_eq!(missing, Err("client-error-not-found".into()));
    }
}
