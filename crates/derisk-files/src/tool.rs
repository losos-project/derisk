//! Running the programs that LosOS has for the drives.

use std::{
    ffi::OsStr,
    process::{Command, Stdio},
};

/// A program that opens or ejects drives.
#[derive(Debug)]
pub(crate) struct Tool<'a>(pub(crate) &'a OsStr);

impl Tool<'_> {
    /// Runs it with `args` until it ends, and gives what it printed, or says
    /// why it did not work.
    pub(crate) fn run(&self, args: &[impl AsRef<OsStr>]) -> Result<String, String> {
        let name = self.0.display();
        let done = Command::new(self.0)
            .args(args)
            .stdin(Stdio::null())
            .output()
            .map_err(|e| format!("cannot run {name}: {e}"))?;
        if done.status.success() {
            return Ok(String::from_utf8_lossy(&done.stdout).into_owned());
        }
        Err(Self::reason(&String::from_utf8_lossy(&done.stderr))
            .map_or_else(|| format!("{name} failed"), str::to_owned))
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
