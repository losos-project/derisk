//! Running the programs that LosOS has for the drives.

use derisk_words::t;
use std::{
    ffi::OsStr,
    io::{self, Write as _},
    process::{Command, Stdio},
};

/// A program that opens or ejects drives.
#[derive(Debug)]
pub(crate) struct Tool<'a>(pub(crate) &'a OsStr);

impl Tool<'_> {
    /// Runs it with `args` until it ends, and gives what it printed, or says
    /// why it did not work.
    pub(crate) fn run(&self, args: &[impl AsRef<OsStr>]) -> Result<String, String> {
        self.run_with(args, None)
    }

    /// The same, with the line `input` for it to read. No argument may have a
    /// password in it, as everyone sees those.
    pub(crate) fn run_with(
        &self,
        args: &[impl AsRef<OsStr>],
        input: Option<&str>,
    ) -> Result<String, String> {
        let name = self.0.display();
        let failed = |e: io::Error| t!("cannot run %{name}: %{error}", name, error = e);
        let mut running = Command::new(self.0)
            .args(args)
            .stdin(input.map_or_else(Stdio::null, |_| Stdio::piped()))
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(failed)?;
        if let (Some(mut to), Some(input)) = (running.stdin.take(), input) {
            // One that ends without reading it says why itself.
            let _ = writeln!(to, "{input}");
        }
        let done = running.wait_with_output().map_err(failed)?;
        if done.status.success() {
            return Ok(String::from_utf8_lossy(&done.stdout).into_owned());
        }
        Err(Self::reason(&String::from_utf8_lossy(&done.stderr))
            .map_or_else(|| t!("%{name} failed", name), str::to_owned))
    }

    /// The first line of `stderr` that says something, such as "STICK is in
    /// use", without the marks of an error report ("Error:   × ...").
    fn reason(stderr: &str) -> Option<&str> {
        stderr
            .lines()
            .map(|line| line.trim_start_matches("Error:").trim_start())
            .map(|line| line.strip_prefix("× ").unwrap_or(line).trim())
            .find(|line| !line.is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_reads_what_it_is_given() {
        let cat = Tool(OsStr::new("cat"));
        assert_eq!(
            cat.run_with(&["-"], Some("secret")).as_deref(),
            Ok("secret\n")
        );
        assert_eq!(cat.run(&["-"]).as_deref(), Ok(""));
    }

    #[test]
    fn the_reason_is_read_from_an_error_report() {
        assert_eq!(
            Tool::reason("Error:   × STICK is in use\n"),
            Some("STICK is in use")
        );
        assert_eq!(
            Tool::reason("\nNot allowed\nhelp: ask\n"),
            Some("Not allowed")
        );
        assert_eq!(Tool::reason("\n"), None);
    }
}
