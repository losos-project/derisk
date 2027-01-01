//! Running the programs that read and change the system, and asking LosOS
//! for the changes only an administrator may make.
//!
//! On LosOS polkit refuses `systemctl start` on a system unit to everyone,
//! administrators included. Units are started by `losos-system`'s service
//! instead (its docs/system-control.md), after polkit has an administrator
//! authenticate in the session's dialog.

use derisk_words::t;
use std::{
    io::{self, Write as _},
    process::{Command, Output, Stdio},
};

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
        Self::finish(&mut Self::command(argv)?, &[])
    }

    /// What `argv` printed in English, whatever language the computer is
    /// in, for a program whose text is read here. It is given `input`.
    pub(crate) fn english<S: AsRef<str>>(argv: &[S], input: &[u8]) -> Result<String, String> {
        Self::finish(Self::command(argv)?.env("LC_ALL", "C.UTF-8"), input)
    }

    /// The same without the system bus, for a program that would ask others
    /// there and mix what they say into what it prints.
    pub(crate) fn off_the_bus<S: AsRef<str>>(argv: &[S]) -> Result<String, String> {
        let mut command = Self::command(argv)?;
        command.env("DBUS_SYSTEM_BUS_ADDRESS", "unix:path=/dev/null");
        Self::finish(command.env("LC_ALL", "C.UTF-8"), &[])
    }

    /// What `argv` prints in `seconds`, for a program that never ends.
    pub(crate) fn overheard<S: AsRef<str>>(seconds: u8, argv: &[S]) -> String {
        Command::new("timeout")
            .arg(seconds.to_string())
            .args(argv.iter().map(AsRef::as_ref))
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .map_or_default(|out| String::from_utf8_lossy(&out.stdout).into_owned())
    }

    fn command<S: AsRef<str>>(argv: &[S]) -> Result<Command, String> {
        let (program, rest) = argv.split_first().ok_or(t!("nothing to run"))?;
        let mut command = Command::new(program.as_ref());
        command.args(rest.iter().map(AsRef::as_ref));
        // By themselves systemd's tools give up after 25 seconds, while the
        // administrator still types the password.
        command.env("SYSTEMD_BUS_TIMEOUT", "5min");
        Ok(command)
    }

    fn finish(command: &mut Command, input: &[u8]) -> Result<String, String> {
        let program = command.get_program().to_string_lossy().into_owned();
        let out = Self::output(command, input)
            .map_err(|e| t!("cannot run %{program}: %{error}", program, error = e))?;
        if out.status.success() {
            Ok(String::from_utf8_lossy(&out.stdout).into_owned())
        } else {
            Err(Self::reason(
                &program,
                &String::from_utf8_lossy(&out.stderr),
            ))
        }
    }

    fn output(command: &mut Command, input: &[u8]) -> io::Result<Output> {
        if input.is_empty() {
            return command.stdin(Stdio::null()).output();
        }
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        if let Some(mut stdin) = child.stdin.take() {
            // A program that ends before it has read it all says why itself.
            let _ = stdin.write_all(input);
        }
        child.wait_with_output()
    }

    /// The line of `stderr` that says why `program` failed: the first. What
    /// follows it is advice for a terminal, such as systemctl's "See system
    /// logs" or losos-system's "help:". A refusal names polkit's action,
    /// which means nothing to a person.
    fn reason(program: &str, stderr: &str) -> String {
        match stderr.lines().map(str::trim).find(|line| !line.is_empty()) {
            Some(line)
                if line.contains("org.losos1.system.") || line.contains("Not Authorized") =>
            {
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
        let printers = "Call failed: Not Authorized for action: org.opensuse.cupspkhelper\n";
        assert!(Program::reason("busctl", printers).contains("an administrator"));
    }

    #[test]
    fn a_failing_program_gives_its_first_line() {
        let argv = ["sh", "-c", "echo why >&2; echo advice >&2; exit 1"];
        assert_eq!(Program::stdout(&argv), Err("why".into()));
        assert_eq!(Program::stdout(&["echo", "on"]), Ok("on\n".into()));
        assert!(Program::stdout::<&str>(&[]).is_err());
        let waits = ["sh", "-c", "echo $SYSTEMD_BUS_TIMEOUT"];
        assert_eq!(Program::stdout(&waits), Ok("5min\n".into()));
    }

    #[test]
    fn a_program_can_be_given_something_and_cut_short() {
        let echo = ["sh", "-c", "cat; echo $LC_ALL"];
        assert_eq!(Program::english(&echo, b"on "), Ok("on C.UTF-8\n".into()));
        let endless = ["sh", "-c", "echo first; exec sleep 60"];
        assert_eq!(Program::overheard(1, &endless), "first\n");
    }
}
