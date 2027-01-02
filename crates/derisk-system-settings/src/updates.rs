//! Whether there is a newer version of the system, on one that updates with
//! systemd-sysupdate. Its service, systemd-sysupdated, lets whoever sits at
//! the computer ask. Nothing is downloaded but the list of versions.

use serde_json::Value;

use crate::admin::Program;

/// The system as systemd-sysupdated updates it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Updates {
    /// Its object on the bus.
    target: String,
}

/// How the system stands to the newest version of it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Newest {
    /// The newest is the one that runs.
    Runs,
    /// This one is installed, and runs from the next start on.
    Starts(String),
    /// This one can be installed.
    Waits(String),
}

impl Updates {
    /// The system's, or `None` where systemd-sysupdate does not update it.
    #[must_use]
    pub fn of_system() -> Option<Self> {
        let path = "/org/freedesktop/sysupdate1";
        let targets = Self::ask(path, "Manager", "ListTargets").ok()?;
        Self::host(&targets)
    }

    /// The system itself among `targets`, where its extensions and machines
    /// are too.
    fn host(targets: &Value) -> Option<Self> {
        let host = targets
            .as_array()?
            .iter()
            .find(|target| target.get(0).and_then(Value::as_str) == Some("host"))?;
        let target = host.get(2)?.as_str()?.to_owned();
        Some(Self { target })
    }

    /// Asks for the newest version, where `running` is the one that runs.
    ///
    /// # Errors
    ///
    /// Returns what the service says when it cannot find out.
    pub fn newest(&self, running: Option<&str>) -> Result<Newest, String> {
        let version = |method: &str| {
            let said = Self::ask(&self.target, "Target", method)?;
            Ok::<_, String>(said.as_str().unwrap_or_default().to_owned())
        };
        let newer = version("CheckNew")?;
        if !newer.is_empty() {
            return Ok(Newest::Waits(newer));
        }
        // The newest that is installed, whether it runs or not.
        let installed = version("GetVersion")?;
        let runs = installed.is_empty() || running.is_none_or(|running| running == installed);
        Ok(if runs {
            Newest::Runs
        } else {
            Newest::Starts(installed)
        })
    }

    /// What `method` of the object at `path` returns.
    fn ask(path: &str, interface: &str, method: &str) -> Result<Value, String> {
        let reply = Program::stdout(&[
            "busctl",
            "--system",
            "--json=short",
            // The answer comes from the network.
            "--timeout=2min",
            "call",
            "org.freedesktop.sysupdate1",
            path,
            &format!("org.freedesktop.sysupdate1.{interface}"),
            method,
        ])?;
        let reply: Value = serde_json::from_str(&reply).map_err(|error| error.to_string())?;
        Ok(reply.pointer("/data/0").cloned().unwrap_or_default())
    }
}

#[cfg(test)]
mod tests;
