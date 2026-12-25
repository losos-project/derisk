//! The apps each machine has: asking its guest for them, and keeping the
//! last list for when it is off.

use std::{
    collections::HashSet,
    path::PathBuf,
    time::{Duration, Instant},
};

use derisk_machines::{GuestApp, setup};

use super::{MachineDisplays, orders::Order};

/// How long after asking a running machine for its apps to ask again while
/// it has not answered: its guest agent comes up some way into its boot.
const APPS_UNANSWERED: Duration = Duration::from_secs(20);

/// How long a machine's list of apps is kept before it is asked again, so
/// an app installed in it shows up without restarting anything.
const APPS_FRESH: Duration = Duration::from_secs(300);

impl MachineDisplays {
    /// Forgets the apps of machines that are gone, and finds those of
    /// machines it has none for yet: the list the machine gave last, kept
    /// on disk, or else the one its template ships.
    pub(super) fn recall_apps(&mut self) {
        let names: HashSet<&str> = self.machines.iter().map(|m| m.name.as_str()).collect();
        self.apps.retain(|name, _| names.contains(name.as_str()));
        let data_dirs = setup::data_dirs();
        for machine in &self.machines {
            if self.apps.contains_key(&machine.name) || machine.is_windows() {
                continue;
            }
            let kept = self
                .cache
                .as_ref()
                .and_then(|dir| std::fs::read_to_string(apps_file(dir, &machine.uuid)).ok())
                .map(|list| derisk_machines::parse_apps(&list).collect());
            let apps = kept.or_else(|| {
                let template = machine.template.as_ref()?;
                derisk_machines::template_apps(&data_dirs, &template.name)
            });
            if let Some(apps) = apps {
                self.apps.insert(machine.name.clone(), apps);
            }
        }
    }

    /// Writes the machine `uuid`'s list of apps where the next session finds
    /// it. A list that cannot be kept only costs a later session the
    /// machine's apps until it runs again.
    pub(super) fn keep_apps(&self, uuid: &str, apps: &[GuestApp]) {
        let Some(dir) = &self.cache else {
            return;
        };
        let file = apps_file(dir, uuid);
        let kept = std::fs::create_dir_all(dir)
            .and_then(|()| std::fs::write(&file, derisk_machines::list_apps(apps)));
        if let Err(e) = kept {
            tracing::debug!(file = %file.display(), error = %e, "cannot keep a machine's apps");
        }
    }

    /// Asks the running machines that have not answered lately which apps
    /// they have, and forgets when it last asked those that stopped, so
    /// each is asked again once it starts. Windows machines are not asked:
    /// their apps open through WinApps, not the guest agent, which has no
    /// `losos-guest-run` to run there.
    pub(super) fn ask_for_apps(&mut self) {
        let running: HashSet<&str> = self
            .machines
            .iter()
            .filter(|m| m.state.is_active())
            .map(|m| m.name.as_str())
            .collect();
        self.answered
            .retain(|name, _| running.contains(name.as_str()));
        self.asked.retain(|name, _| running.contains(name.as_str()));
        for machine in &self.machines {
            let name = machine.name.as_str();
            if !running.contains(name) || machine.is_windows() {
                continue;
            }
            if self
                .answered
                .get(name)
                .is_some_and(|t| t.elapsed() < APPS_FRESH)
            {
                continue;
            }
            if self
                .asked
                .get(name)
                .is_some_and(|t| t.elapsed() < APPS_UNANSWERED)
            {
                continue;
            }
            // Asked or not, the clock restarts: a full queue now is a
            // busy thread, and asking again next second would not help.
            self.asked.insert(name.to_owned(), Instant::now());
            let _ = self.orders.try_send(Order::Apps(name.to_owned()));
        }
    }
}

/// Where the session keeps machines' lists of apps:
/// `$XDG_CACHE_HOME/derisk/machines`, or `~/.cache/derisk/machines`.
pub(super) fn cache_dir() -> Option<PathBuf> {
    let cache = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".cache")))?;
    Some(cache.join("derisk").join("machines"))
}

/// The file the machine `uuid`'s list of apps is kept in. By UUID, not
/// name, so a machine made again under an old name starts from its own
/// template's list rather than the old machine's.
fn apps_file(dir: &std::path::Path, uuid: &str) -> PathBuf {
    let uuid: String = uuid
        .chars()
        .filter(|c| c.is_ascii_hexdigit() || *c == '-')
        .collect();
    dir.join(format!("{uuid}.apps"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_machines_apps_are_kept_by_its_uuid_alone() {
        let dir = std::path::Path::new("/home/u/.cache/derisk/machines");
        assert_eq!(
            apps_file(dir, "6f1c2d9e-0a7b-4e33-9c1d-2b8f5e6a7c90"),
            dir.join("6f1c2d9e-0a7b-4e33-9c1d-2b8f5e6a7c90.apps")
        );
        // Whatever libvirt says the UUID is, the file stays in the directory.
        assert_eq!(apps_file(dir, "../../x"), dir.join(".apps"));
    }
}
