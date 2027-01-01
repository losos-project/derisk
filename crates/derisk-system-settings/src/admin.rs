//! Running the programs that read and change the system, and asking LosOS
//! for the changes only an administrator may make.
//!
//! On LosOS polkit refuses `systemctl start` on a system unit to everyone,
//! administrators included. Units are started by `losos-system`'s service
//! instead (its docs/system-control.md), after polkit has an administrator
//! authenticate in the session's dialog.

use derisk_words::t;
use std::process::{Command, Stdio};

/// A system unit of LosOS's that changes a setting when it is started.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Unit(String);

impl Unit {
    /// The instance `instance` of the template `template`.
    pub(crate) fn instance(template: &str, instance: &str) -> Self {
        Self(format!("{template}@{instance}.service"))
    }

    /// The command that has it started.
    pub(crate) fn start_argv(self) -> [String; 3] {
        ["losos-system".into(), "start".into(), self.0]
    }
}

/// A program and its arguments, run to its end.
pub(crate) struct Program;

impl Program {
    /// What `argv` printed, or why it failed.
    pub(crate) fn stdout<S: AsRef<str>>(argv: &[S]) -> Result<String, String> {
        let (program, rest) = argv.split_first().ok_or(t!("nothing to run"))?;
        let program = program.as_ref();
        let out = Command::new(program)
            .args(rest.iter().map(AsRef::as_ref))
            .stdin(Stdio::null())
            .output()
            .map_err(|e| t!("cannot run %{program}: %{error}", program, error = e))?;
        if out.status.success() {
            Ok(String::from_utf8_lossy(&out.stdout).into_owned())
        } else {
            Err(Self::reason(program, &String::from_utf8_lossy(&out.stderr)))
        }
    }

    /// The line of `stderr` that says why `program` failed: the first. What
    /// follows it is advice for a terminal, such as systemctl's "See system
    /// logs" or losos-system's "help:". A refusal names polkit's action,
    /// which means nothing to a person.
    fn reason(program: &str, stderr: &str) -> String {
        match stderr.lines().map(str::trim).find(|line| !line.is_empty()) {
            Some(line) if line.contains("org.losos1.system.") => {
                t!("Nothing changed: an administrator has to authenticate first.").into()
            }
            Some(line) => line.to_owned(),
            None => t!("%{program} failed", program),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_unit_is_started_through_losos_system() {
        assert_eq!(
            Unit::instance("losos-schizo", "on").start_argv(),
            ["losos-system", "start", "losos-schizo@on.service"]
        );
    }

    #[test]
    fn the_reason_is_the_error_and_not_the_advice_after_it() {
        assert_eq!(
            Program::reason(
                "systemctl",
                "Failed to start a.service: Access denied\n\
                 See system logs and 'systemctl status a.service' for details.\n"
            ),
            "Failed to start a.service: Access denied"
        );
        assert_eq!(
            Program::reason(
                "losos-system",
                "start a.service: failed; journalctl -u a.service says why\n"
            ),
            "start a.service: failed; journalctl -u a.service says why"
        );
        assert_eq!(Program::reason("losos-system", "\n"), "losos-system failed");
    }

    #[test]
    fn a_refusal_says_who_has_to_authenticate() {
        let refused = "not allowed to org.losos1.system.manage-units\n\
                       help: an administrator has to authenticate; polkit asks\n";
        assert!(Program::reason("losos-system", refused).contains("an administrator"));
        assert!(!Program::reason("losos-system", refused).contains("org.losos1"));
    }

    #[test]
    fn a_failing_program_gives_its_first_line() {
        let argv = ["sh", "-c", "echo why >&2; echo advice >&2; exit 1"];
        assert_eq!(Program::stdout(&argv), Err("why".into()));
        assert_eq!(Program::stdout(&["echo", "on"]), Ok("on\n".into()));
        assert!(Program::stdout::<&str>(&[]).is_err());
    }
}
