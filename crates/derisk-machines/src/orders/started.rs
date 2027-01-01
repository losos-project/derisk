//! A machine that was just started, until it lists its apps.

use derisk_words::t;

use super::{Act, AppList, MachinesModel, Unlisted};

impl MachinesModel {
    /// Remembers that `act` is being done to the machine `name`.
    pub(super) fn begin(&mut self, act: Act, name: &str) {
        let started = (act == Act::Start).then(|| (name.to_owned(), false));
        self.pending_start.clone_from(&started);
        self.set_started(started);
    }

    /// A machine that just started is not ready until it lists its apps, so
    /// "Started" waits for that list instead of saying so while it boots.
    pub(super) fn wait_for_apps(&mut self) {
        let Some((name, _)) = self.pending_start.take() else {
            return;
        };
        if !matches!(self.status, Some(Ok(_))) {
            return;
        }
        self.asked.remove(&name);
        self.ask_apps(&name, false);
        if self.asked.contains_key(&name) {
            self.busy = Some(t!("Waiting for %{name}'s apps", name));
            self.status = None;
            self.pending_start = Some((name, true));
        }
    }

    /// Takes in which apps `machine` has.
    pub(super) fn listed(&mut self, machine: &str, apps: AppList) {
        if self
            .pending_start
            .as_ref()
            .is_some_and(|(name, returned)| *returned && name == machine)
        {
            self.pending_start = None;
            self.busy = None;
            self.status = Some(Self::started_after_apps(machine, &apps));
        }
        if let Some(entry) = self.asked.get_mut(machine) {
            entry.1 = Some(apps);
        }
    }

    /// What the bar says once a machine that just started has been asked for
    /// its apps. Where that takes a password, the page asks for it, not the
    /// start.
    fn started_after_apps(name: &str, apps: &AppList) -> Result<String, String> {
        match apps {
            Ok(_) | Err(Unlisted::Password) => Ok(t!("Started %{name}", name)),
            Err(Unlisted::Unanswered) => Err(t!(
                "%{name} is running, but its apps could not be listed",
                name
            )),
        }
    }
}

#[cfg(test)]
mod tests;
