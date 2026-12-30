//! The connection that can change machines, and what may open it.

use std::process::{Command, Stdio};

use crate::{Hypervisor, Result};

/// A connection that can change machines, opened when it is first needed
/// and kept.
///
/// polkit gives an administrator one outright and asks anyone else for an
/// administrator's password. Only something a person pressed may put that
/// question on the screen, so whoever needs the connection says which it is.
pub struct Manager {
    open: Option<Hypervisor>,
    connect: fn() -> Result<Hypervisor>,
    granted: fn() -> bool,
    /// Whether polkit has said yes, which it does not take back while the
    /// person is signed in.
    trusted: bool,
}

impl Default for Manager {
    fn default() -> Self {
        Self::with(Hypervisor::open, Self::polkit_grants)
    }
}

impl Manager {
    /// One that opens its connection with `connect`, and has `granted` say
    /// whether polkit would let it without asking anybody. Tests hand in
    /// their own.
    pub fn with(connect: fn() -> Result<Hypervisor>, granted: fn() -> bool) -> Self {
        Self {
            open: None,
            connect,
            granted,
            trusted: false,
        }
    }

    /// The connection for what the person asked for: polkit may ask for a
    /// password first.
    ///
    /// # Errors
    /// When what runs them does not answer or polkit does not allow it.
    pub fn for_person(&mut self) -> Result<&Hypervisor> {
        let open = match self.open.take() {
            Some(open) => open,
            None => (self.connect)()?,
        };
        Ok(self.open.insert(open))
    }

    /// The connection for what the desktop does by itself, if polkit asks
    /// nobody for it. It is asked about each thing that is done over one, so
    /// one that a person opened does not serve here.
    pub fn for_desktop(&mut self) -> Option<&Hypervisor> {
        self.trusted = self.trusted || (self.granted)();
        if !self.trusted {
            return None;
        }
        self.for_person()
            .inspect_err(|error| tracing::debug!(%error, "cannot manage the machines"))
            .ok()
    }

    /// Closes the connection, for one that stopped answering.
    pub fn close(&mut self) {
        self.open = None;
    }

    /// Asks polkit, which shows no dialog for this. The question is about
    /// the process asking, not derisk: a password typed for derisk counts
    /// for derisk alone. No answer is a no. libvirt's own action is of an
    /// older LosOS, which keeps the machines there.
    fn polkit_grants() -> bool {
        Command::new("sh")
            .args([
                "-c",
                "pkcheck --action-id org.losos.machines.manage --process $$ \
                 || exec pkcheck --action-id org.libvirt.unix.manage --process $$",
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|status| status.success())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Error;

    /// Stands in for the keeper: its refusal shows that it was asked.
    fn reached() -> Result<Hypervisor> {
        Err(Error::Hypervisor("reached".into()))
    }

    fn not_to_be_reached() -> Result<Hypervisor> {
        panic!("a connection was opened that polkit would ask about")
    }

    #[test]
    fn the_desktop_opens_nothing_polkit_would_ask_about() {
        let mut manager = Manager::with(not_to_be_reached, || false);
        assert!(manager.for_desktop().is_none());
    }

    #[test]
    fn a_person_is_not_stopped_from_being_asked() {
        let mut manager = Manager::with(reached, || false);
        let refused = manager.for_person().err().map(|e| e.to_string());
        assert_eq!(refused.as_deref(), Some("reached"));
    }
}
