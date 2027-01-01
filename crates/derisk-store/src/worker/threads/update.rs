//! Updating apps, and telling an update from flatpak not having asked.

use super::{super::Event, orders::Orders, top_bar::TopBar};
use derisk_words::t;

impl Orders<'_> {
    /// Updates `app` (its ID and name), or everything with an update.
    pub(super) fn update(&self, app: Option<&(String, String)>) -> Result<String, String> {
        self.stoppable(&match app {
            Some((_, name)) => t!("Updating %{name}", name),
            None => t!("Updating every app").into(),
        });
        let id = app.map(|(id, _)| id.as_str());
        let mut args = vec!["update", "-y"];
        args.extend(id);
        let mut bar = TopBar::here();
        let out = self.flatpak.run(&args, &self.stop, &mut |line| {
            self.printed(line);
            bar.printed(line);
        })?;
        drop(bar);
        if Self::changed(&out) {
            self.tell(Event::Updated(id.map(str::to_owned)));
            return Ok(match app {
                Some((_, name)) => t!("Updated %{name}", name),
                None => t!("Every app is up to date").into(),
            });
        }
        // Without a network flatpak says "Nothing to update" too, and that
        // it went well. Only a check that reached the remotes knows better.
        self.stoppable(t!("Checking for updates"));
        let left = self.checks.wait(&self.stop)?;
        match app {
            _ if left.iter().any(|left| id.is_none_or(|id| left == id)) => {
                Err(t!("flatpak updated nothing, though there is an update").into())
            }
            Some((_, name)) => Ok(t!("%{name} is up to date", name)),
            None => Ok(t!("Every app is up to date").into()),
        }
    }

    /// Whether flatpak did anything, by the lines it prints of each thing
    /// it does: `Updating…`, `Updating 1/3… 8%`. `Updating appstream data
    /// for remote flathub` is none: it says that offline too.
    fn changed(out: &str) -> bool {
        let done = ["Updating", "Installing", "Uninstalling"];
        out.lines()
            .filter_map(|line| {
                done.iter()
                    .find_map(|done| line.trim_start().strip_prefix(done))
            })
            .any(|rest| {
                let rest = rest.trim_start();
                rest.starts_with(|c: char| c == '…' || c.is_ascii_digit())
            })
    }
}
