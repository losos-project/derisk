//! Running `losos-backup`, and the sign-in it prints a link and a code for.

use derisk_words::t;
use std::{
    io::{BufRead, BufReader, Write},
    process::{Command, Stdio},
    sync::mpsc,
};

use serde_json::Value;

/// Runs `argv` with `stdin`, returning what it printed, or the last line
/// of what it said went wrong.
pub(super) fn run(argv: &[String], stdin: Option<String>) -> Result<String, String> {
    let mut child = Command::new(&argv[0])
        .args(&argv[1..])
        .stdin(if stdin.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| t!("Cannot run %{argv}: %{error}", argv = argv[0], error = e))?;
    if let (Some(text), Some(mut pipe)) = (stdin, child.stdin.take()) {
        let _ = pipe.write_all(text.as_bytes());
    }
    let out = child
        .wait_with_output()
        .map_err(|e| t!("%{argv} failed: %{error}", argv = argv[0], error = e))?;
    if out.status.success() {
        return Ok(String::from_utf8_lossy(&out.stdout).into_owned());
    }
    // losos-backup reports through miette, whose line starts with a cross.
    let err = String::from_utf8_lossy(&out.stderr);
    Err(err
        .lines()
        .map(|l| l.trim().trim_start_matches('×').trim())
        .rfind(|l| !l.is_empty())
        .map_or_else(|| t!("%{argv} failed", argv = argv[0]), str::to_owned))
}

/// LosOS Login's step of `losos-backup sign-in box`: the page to open and
/// the code to enter there.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Prompt {
    /// LosOS Login's page with the code in it.
    pub link: String,
    /// The code, to compare with the page or type into it.
    pub code: String,
}

/// Reads the line `losos-backup sign-in box` prints first.
#[must_use]
pub fn parse_prompt(printed: &str) -> Option<Prompt> {
    let v: Value = serde_json::from_str(printed).ok()?;
    let link = v.get("link")?.as_str()?;
    // Only LosOS Login's page goes to the browser, never an option.
    if !link.starts_with("https://") {
        return None;
    }
    Some(Prompt {
        link: link.to_owned(),
        code: v.get("code")?.as_str()?.to_owned(),
    })
}

/// [`run`] for `sign-in box`: the prompt goes to `prompt` as soon as it is
/// printed, and the result when the person has approved it or it failed.
pub(super) fn run_sign_in(
    argv: &[String],
    prompt: &mpsc::Sender<Prompt>,
) -> Result<String, String> {
    let mut child = Command::new(&argv[0])
        .args(&argv[1..])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| t!("Cannot run %{argv}: %{error}", argv = argv[0], error = e))?;
    let mut last = String::new();
    if let Some(out) = child.stdout.take() {
        for line in BufReader::new(out).lines().map_while(Result::ok) {
            if let Some(p) = parse_prompt(&line) {
                let _ = prompt.send(p);
            } else {
                last = line;
            }
        }
    }
    let out = child
        .wait_with_output()
        .map_err(|e| t!("%{argv} failed: %{error}", argv = argv[0], error = e))?;
    if out.status.success() {
        return Ok(last);
    }
    let err = String::from_utf8_lossy(&out.stderr);
    Err(err
        .lines()
        .map(|l| l.trim().trim_start_matches('×').trim())
        .rfind(|l| !l.is_empty())
        .map_or_else(|| t!("%{argv} failed", argv = argv[0]), str::to_owned))
}

pub(super) fn backup(args: &[&str]) -> Vec<String> {
    std::iter::once("losos-backup")
        .chain(args.iter().copied())
        .map(str::to_owned)
        .collect()
}
