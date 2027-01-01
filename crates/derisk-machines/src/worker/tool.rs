//! `losos-machine`, which makes and removes machines.

use derisk_words::t;
use std::{
    io::{BufRead, BufReader},
    path::PathBuf,
    process::{Command, Stdio},
};

use crossbeam_channel::{Sender, bounded};

use super::Event;
use crate::Label;

/// `losos-machine create`'s arguments.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Create {
    pub name: String,
    pub image: PathBuf,
    pub label: Label,
    pub memory_mib: u32,
    pub cpus: u32,
    pub disk_gib: u32,
}

impl Create {
    /// The `losos-machine` command line, after the program.
    pub fn args(&self) -> Vec<String> {
        vec![
            "create".into(),
            self.name.clone(),
            "--image".into(),
            self.image.display().to_string(),
            "--label".into(),
            self.label.name().into(),
            "--memory".into(),
            self.memory_mib.to_string(),
            "--cpus".into(),
            self.cpus.to_string(),
            "--disk".into(),
            self.disk_gib.to_string(),
        ]
    }
}

/// Runs `losos-machine` with `args`, sending each line it prints, and fails
/// with its last line of complaint when it fails.
pub(super) fn machine_tool(args: &[String], events: &Sender<Event>) -> Result<(), String> {
    let mut child = Command::new("losos-machine")
        .args(args)
        // Its lines are shown as they are, in the app rather than a
        // terminal: without this its log lines carry colour escapes.
        .env("NO_COLOR", "1")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| t!("cannot run losos-machine: %{error}", error = e))?;
    let (stdout, stderr) = (child.stdout.take(), child.stderr.take());
    let (lines_tx, lines) = bounded::<(bool, String)>(64);
    let mut complaints = Vec::new();
    std::thread::scope(|scope| {
        let streams: [(bool, Option<Box<dyn std::io::Read + Send>>); 2] = [
            (false, stdout.map(|s| Box::new(s) as _)),
            (true, stderr.map(|s| Box::new(s) as _)),
        ];
        for (is_stderr, stream) in streams {
            let Some(stream) = stream else { continue };
            let lines_tx = lines_tx.clone();
            scope.spawn(move || {
                for line in BufReader::new(stream).lines().map_while(Result::ok) {
                    if lines_tx.send((is_stderr, line)).is_err() {
                        return;
                    }
                }
            });
        }
        drop(lines_tx);
        for (is_stderr, line) in lines {
            if is_stderr && !line.trim().is_empty() {
                complaints.push(line.clone());
            }
            let _ = events.send(Event::Line(line));
        }
    });
    let status = child
        .wait()
        .map_err(|e| t!("losos-machine: %{error}", error = e))?;
    if status.success() {
        Ok(())
    } else {
        Err(complaint(&complaints)
            .unwrap_or_else(|| t!("losos-machine failed (%{status})", status)))
    }
}

/// The line of `losos-machine`'s standard error that says what went wrong:
/// miette marks the report's message with `×` (or `Error:` without its
/// graphical theme); a warning it logged on the way is not it.
fn complaint(stderr: &[String]) -> Option<String> {
    stderr
        .iter()
        .find_map(|line| {
            let line = line.trim();
            line.strip_prefix('×')
                .or_else(|| line.strip_prefix("Error:"))
                .map(|message| message.trim().to_owned())
        })
        .or_else(|| stderr.last().map(|line| line.trim().to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn complaints() {
        let stderr = [
            "WARN a warning on the way".to_owned(),
            "  × there is no machine called work".to_owned(),
            "  help: `losos-machine list` lists them".to_owned(),
        ];
        assert_eq!(
            complaint(&stderr).as_deref(),
            Some("there is no machine called work")
        );
        assert_eq!(
            complaint(&["Error: it failed".to_owned()]).as_deref(),
            Some("it failed")
        );
        assert_eq!(complaint(&["odd".to_owned()]).as_deref(), Some("odd"));
        assert_eq!(complaint(&[]), None);
    }

    #[test]
    fn create_arguments() {
        let create = Create {
            name: "work".into(),
            image: "/run/current-system/sw/share/losos/machines/losos-guest.qcow2".into(),
            label: Label::Blue,
            memory_mib: 4096,
            cpus: 4,
            disk_gib: 64,
        };
        assert_eq!(
            create.args().join(" "),
            "create work \
             --image /run/current-system/sw/share/losos/machines/losos-guest.qcow2 \
             --label blue --memory 4096 --cpus 4 --disk 64"
        );
    }
}
