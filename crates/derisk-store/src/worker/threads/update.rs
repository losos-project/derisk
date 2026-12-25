//! Updating apps, and telling an update from flatpak not having asked.

use super::{super::Event, orders::Orders};

impl Orders<'_> {
    /// Updates `app` (its ID and name), or everything with an update.
    pub(super) fn update(&self, app: Option<&(String, String)>) -> Result<String, String> {
        self.doing(&match app {
            Some((_, name)) => format!("Updating {name}"),
            None => "Updating every app".into(),
        });
        let id = app.map(|(id, _)| id.as_str());
        let mut args = vec!["update", "--noninteractive", "-y"];
        args.extend(id);
        let out = self.flatpak(&args)?;
        if Self::changed(&out) {
            self.tell(Event::Updated(id.map(str::to_owned)));
            return Ok(match app {
                Some((_, name)) => format!("Updated {name}"),
                None => "Every app is up to date".into(),
            });
        }
        // Without a network flatpak says "Nothing to update" too, and that
        // it went well. Only a check that reached Flathub knows better.
        self.doing("Checking for updates");
        let left = self.checks.wait()?;
        match app {
            _ if left.iter().any(|left| id.is_none_or(|id| left == id)) => {
                Err("flatpak updated nothing, though there is an update".into())
            }
            Some((_, name)) => Ok(format!("{name} is up to date")),
            None => Ok("Every app is up to date".into()),
        }
    }

    /// Whether flatpak did anything, by the lines it prints of each thing
    /// it does: `Updating…`, `Updating 1/3… 8%`.
    fn changed(out: &str) -> bool {
        let done = ["Updating", "Installing", "Uninstalling"];
        out.lines()
            .any(|line| done.iter().any(|done| line.trim_start().starts_with(done)))
    }
}
