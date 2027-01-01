//! The commands that save the choices.

use derisk_install::locale;
use derisk_words::t;

use crate::Choices;

/// A command the setup runs to save a choice.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Task {
    /// What the progress list says while it runs.
    pub label: &'static str,
    /// The command line.
    pub argv: Vec<String>,
    /// Extra environment, for secrets that must not be on a command line.
    pub env: Vec<(String, String)>,
}

/// The commands that save `choices`, in order. The account comes last: it
/// takes longest (homed formats an encrypted home area) and is the one
/// most likely to be refused, by the password policy, so everything else is
/// already saved when the person is sent back to fix it.
///
/// The user joins `wheel`, which is how run0, polkit and Flatpak know who
/// administers the machine, and [`Choices::groups`]. The password goes through `NEWPASSWORD`, which
/// homectl reads instead of asking, so it never shows in `ps`.
pub fn plan(choices: &Choices) -> Vec<Task> {
    let mut tasks = Vec::new();
    if !choices.locale.is_empty() {
        tasks.push(Task {
            label: t!("Language"),
            argv: locale::set_locale_argv(&choices.locale),
            env: Vec::new(),
        });
    }
    if !choices.layout.is_empty() {
        tasks.push(Task {
            label: t!("Keyboard"),
            argv: locale::set_keyboard_argv(&choices.layout, &choices.variant),
            env: Vec::new(),
        });
    }
    if !choices.time_zone.is_empty() {
        tasks.push(Task {
            label: t!("Time zone"),
            argv: locale::set_time_zone_argv(&choices.time_zone),
            env: Vec::new(),
        });
    }
    let account = &choices.account;
    tasks.push(Task {
        label: t!("Your account"),
        argv: vec![
            "homectl".into(),
            "create".into(),
            account.user_name.clone(),
            format!("--real-name={}", account.real_name.trim()),
            format!(
                "--member-of={}",
                std::iter::once("wheel")
                    .chain(choices.groups.iter().map(String::as_str))
                    .collect::<Vec<_>>()
                    .join(",")
            ),
            // No --language: systemd 261's homectl turns it into a record
            // with `"perMachine": null`, which it then refuses as "not an
            // array". The session takes its language from localed's
            // /etc/locale.conf, which the Language task sets.
            format!("--timezone={}", choices.time_zone),
        ]
        .into_iter()
        // With no policy the age options would only clear fields a new
        // record does not have; the filter below drops them.
        .chain(choices.password_age.homectl_args())
        .filter(|a| !a.ends_with('='))
        .collect(),
        env: vec![("NEWPASSWORD".into(), account.password.clone())],
    });
    tasks
}
