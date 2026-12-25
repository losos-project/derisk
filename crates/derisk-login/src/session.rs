//! What `derisk greeter` is asked to do, and the session it starts.

/// What `derisk greeter` was asked to do.
#[derive(Debug, Default)]
pub struct Options {
    /// Who to fill in. Empty: the only regular user, if there is one.
    pub user: Option<String>,
    /// The session greetd starts, as a command line.
    pub command: Vec<String>,
    /// Extra `KEY=VALUE` pairs for the session's environment.
    pub env: Vec<String>,
}

impl Options {
    /// The arguments [`Options::parse`] reads back into these options.
    #[must_use]
    pub fn to_args(&self) -> Vec<String> {
        let mut args = Vec::new();
        if let Some(user) = &self.user {
            args.extend(["--user".to_owned(), user.clone()]);
        }
        for pair in &self.env {
            args.extend(["--env".to_owned(), pair.clone()]);
        }
        args.push("--".to_owned());
        args.extend(self.command.iter().cloned());
        args
    }

    /// Reads `derisk greeter`'s arguments (what follows `greeter`).
    ///
    /// # Errors
    /// When an option is unknown or lacks its value.
    pub fn parse(args: &[String]) -> std::result::Result<Self, String> {
        let mut options = Self::default();
        let mut it = args.iter();
        while let Some(arg) = it.next() {
            match arg.as_str() {
                "--user" => options.user = Some(it.next().ok_or("--user needs a name")?.clone()),
                "--env" => {
                    let pair = it.next().ok_or("--env needs KEY=VALUE")?;
                    if !pair.contains('=') {
                        return Err("--env needs KEY=VALUE".into());
                    }
                    options.env.push(pair.clone());
                }
                "--" => {
                    options.command = it.cloned().collect();
                    break;
                }
                other => return Err(format!("unknown greeter option: {other}")),
            }
        }
        Ok(options)
    }
}

/// The session a greeter run as `greeter` (its whole command line, `derisk
/// greeter ... -- <session>`) would start, with its environment: what the
/// display manager starts itself when it logs someone in without one.
#[must_use]
pub fn session_of(greeter: &[String]) -> Option<(Vec<String>, Vec<String>)> {
    let at = greeter.iter().position(|arg| arg == "greeter")?;
    let options = Options::parse(&greeter[at + 1..]).ok()?;
    (!options.command.is_empty()).then(|| (options.command, session_env(options.env)))
}

/// The session's environment unless `--env` overrides a key: a Wayland
/// session of the derisk desktop, for `pam_systemd`'s session type and for
/// portals and toolkits choosing a backend.
const SESSION_ENV: [&str; 3] = [
    "XDG_SESSION_TYPE=wayland",
    "XDG_SESSION_DESKTOP=derisk",
    "XDG_CURRENT_DESKTOP=derisk",
];

/// `env` with `defaults` added for every key it does not set.
#[must_use]
pub fn session_env(env: Vec<String>) -> Vec<String> {
    let key = |pair: &str| pair.split('=').next().unwrap_or_default().to_owned();
    let mut out = env;
    for default in SESSION_ENV {
        if !out.iter().any(|pair| key(pair) == key(default)) {
            out.push(default.to_owned());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn options_round_trip_through_their_arguments() {
        let argv = |s: &str| s.split(' ').map(str::to_owned).collect::<Vec<_>>();
        let options = Options::parse(&argv(
            "--user ada --env A=1 -- /bin/derisk session --execute",
        ))
        .unwrap();
        let again = Options::parse(&options.to_args()).unwrap();
        assert_eq!(again.user.as_deref(), Some("ada"));
        assert_eq!(again.env, ["A=1"]);
        assert_eq!(again.command, ["/bin/derisk", "session", "--execute"]);
    }

    #[test]
    fn session_env_keeps_overrides() {
        let env = session_env(vec!["XDG_CURRENT_DESKTOP=other".into()]);
        assert!(env.contains(&"XDG_CURRENT_DESKTOP=other".to_owned()));
        assert!(!env.contains(&"XDG_CURRENT_DESKTOP=derisk".to_owned()));
        assert!(env.contains(&"XDG_SESSION_TYPE=wayland".to_owned()));
    }

    #[test]
    fn the_display_manager_finds_the_session_in_the_greeters_command() {
        let argv = |s: &str| s.split(' ').map(str::to_owned).collect::<Vec<_>>();
        let (cmd, env) = session_of(&argv(
            "/bin/derisk greeter --env XDG_CURRENT_DESKTOP=x -- /bin/derisk session --execute",
        ))
        .unwrap();
        assert_eq!(cmd, ["/bin/derisk", "session", "--execute"]);
        assert!(env.contains(&"XDG_CURRENT_DESKTOP=x".to_owned()));
        assert!(env.contains(&"XDG_SESSION_TYPE=wayland".to_owned()));
        assert!(session_of(&argv("/bin/derisk greeter")).is_none());
        assert!(session_of(&argv("/bin/other -- session")).is_none());
    }
}
