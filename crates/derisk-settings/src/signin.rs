//! The Sign-in page: the password and when it expires, fingerprints,
//! verification codes, and security keys.
//!
//! Everything here applies at once, like the Privacy page's Flatpak
//! permissions, because none of it is derisk's own setting: the password
//! and security keys live in the person's systemd-homed record (changed with
//! `homectl`, which homed lets an owner do to their own account), the
//! fingerprints in fprintd (`fprintd-enroll`), and the codes' secret in
//! `~/.google_authenticator` ([`crate::totp`]). The commands run on a
//! worker thread, each line they print shown as it comes, so a reader
//! asking for the next touch or a key asking to be tapped is seen while it
//! waits.
//!
//! What the system asks for at login is the system's to decide (its PAM
//! stack); this page only sets up what the person brings.

use std::{
    io::{BufRead, BufReader},
    process::{Command, Stdio},
    sync::mpsc,
    time::UNIX_EPOCH,
};

mod actions;
pub mod state;

pub(crate) use state::wipe;

/// A command the page runs, with secrets passed in its environment.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Job {
    /// What the status line calls it.
    pub label: &'static str,
    /// The command line.
    pub argv: Vec<String>,
    /// `KEY=VALUE` pairs homectl reads instead of asking: `PASSWORD`,
    /// `NEWPASSWORD`, `PIN`. Never on the command line, where `ps` shows it.
    pub env: Vec<(String, String)>,
}

/// Changes `user`'s password from `current` to `new`.
pub fn change_password(user: &str, current: &str, new: &str) -> Job {
    Job {
        label: "Changing the password",
        argv: vec!["homectl".into(), "passwd".into(), user.into()],
        env: vec![
            ("PASSWORD".into(), current.into()),
            ("NEWPASSWORD".into(), new.into()),
        ],
    }
}

/// Makes the security key plugged in now the one that unlocks `user`'s
/// account, with `pin` when it has one. homectl replaces any key set up
/// before: it enrolls the list it is given.
pub fn set_up_key(user: &str, password: &str, pin: &str) -> Job {
    let mut env = vec![("PASSWORD".into(), password.into())];
    if !pin.is_empty() {
        env.push(("PIN".into(), pin.into()));
    }
    Job {
        label: "Setting up the security key",
        argv: vec![
            "homectl".into(),
            "update".into(),
            user.into(),
            "--fido2-device=auto".into(),
            // No terminal to ask on: a missing PIN fails with a message
            // instead of waiting for one.
            "--no-ask-password".into(),
        ],
        env,
    }
}

/// Removes every security key from `user`'s account.
pub fn remove_keys(user: &str, password: &str) -> Job {
    Job {
        label: "Removing security keys",
        argv: vec![
            "homectl".into(),
            "update".into(),
            user.into(),
            "--fido2-device=".into(),
            "--no-ask-password".into(),
        ],
        env: vec![("PASSWORD".into(), password.into())],
    }
}

/// Enrolls `finger` (fprintd's name, such as `right-index-finger`).
pub fn enroll(finger: &str) -> Job {
    Job {
        label: "Adding a fingerprint",
        argv: vec!["fprintd-enroll".into(), "-f".into(), finger.into()],
        env: Vec::new(),
    }
}

/// Deletes all of `user`'s fingerprints.
pub fn delete_fingerprints(user: &str) -> Job {
    Job {
        label: "Removing fingerprints",
        argv: vec!["fprintd-delete".into(), user.into()],
        env: Vec::new(),
    }
}

/// Fingers fprintd can enroll, with their labels, in the order offered.
pub const FINGERS: [(&str, &str); 10] = [
    ("right-index-finger", "Right index finger"),
    ("left-index-finger", "Left index finger"),
    ("right-thumb", "Right thumb"),
    ("left-thumb", "Left thumb"),
    ("right-middle-finger", "Right middle finger"),
    ("left-middle-finger", "Left middle finger"),
    ("right-ring-finger", "Right ring finger"),
    ("left-ring-finger", "Left ring finger"),
    ("right-little-finger", "Right little finger"),
    ("left-little-finger", "Left little finger"),
];

/// What finger `name` (as fprintd lists it) is called to the person.
pub fn finger_label(name: &str) -> &str {
    FINGERS
        .iter()
        .find(|(n, _)| *n == name)
        .map_or(name, |(_, label)| label)
}

/// What `fprintd-list` said about the reader.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Reader {
    /// There is no reader (or no fprintd).
    None,
    /// The fingers enrolled, by fprintd's names.
    Enrolled(Vec<String>),
}

/// Reads `fprintd-list <user>`'s output.
pub fn parse_fprintd_list(output: &str) -> Reader {
    if output.trim().is_empty() || output.contains("No devices available") {
        return Reader::None;
    }
    Reader::Enrolled(
        output
            .lines()
            .filter_map(|line| line.trim().strip_prefix("- #"))
            .filter_map(|rest| rest.split_once(": "))
            .map(|(_, finger)| finger.trim().to_owned())
            .collect(),
    )
}

/// Says what one of `fprintd-enroll`'s lines means for the person at the
/// reader, or `None` for lines that are not news.
pub fn enroll_message(line: &str) -> Option<&'static str> {
    let result = line.trim().strip_prefix("Enroll result: ")?;
    Some(match result {
        "enroll-stage-passed" => "Got it. Lift your finger and place it again.",
        "enroll-completed" => "Fingerprint added.",
        "enroll-retry-scan" => "That scan didn't take. Place your finger again.",
        "enroll-swipe-too-short" => "Swipe too short. Try again.",
        "enroll-finger-not-centered" => "Center your finger on the reader and try again.",
        "enroll-remove-and-retry" => "Lift your finger and try again.",
        "enroll-duplicate" => "That finger is already enrolled.",
        "enroll-data-full" => "The reader has no room for another fingerprint.",
        "enroll-disconnected" => "The reader was disconnected.",
        _ => "The fingerprint could not be added.",
    })
}

/// What the person's homed record says, for this page.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Account {
    /// Whether homed knows the account; the password and security key
    /// sections need it.
    pub homed: bool,
    /// Security keys that unlock it.
    pub keys: usize,
    /// When the password expires.
    pub expiry: Option<Expiry>,
}

/// Where a password stands.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Expiry {
    /// No maximum age is set.
    Never,
    /// It expires in this many whole days (0: within a day).
    InDays(u64),
    /// It has expired; the next login asks for a new one.
    Expired,
}

const DAY_USEC: u64 = 24 * 60 * 60 * 1_000_000;

impl Account {
    /// Reads `homectl inspect --json=short` output at `now_usec`
    /// (microseconds since the epoch, homed's unit).
    pub fn parse(json: &str, now_usec: u64) -> Self {
        let Ok(record) = serde_json::from_str::<serde_json::Value>(json) else {
            return Self::default();
        };
        if record.get("userName").is_none() {
            return Self::default();
        }
        let field = |name: &str| record.get(name).and_then(serde_json::Value::as_u64);
        let expiry = match (
            field("passwordChangeMaxUSec"),
            field("lastPasswordChangeUSec"),
        ) {
            (Some(max), Some(changed)) if max != u64::MAX => {
                let ends = changed.saturating_add(max);
                if ends <= now_usec {
                    Expiry::Expired
                } else {
                    Expiry::InDays((ends - now_usec) / DAY_USEC)
                }
            }
            _ => Expiry::Never,
        };
        Self {
            homed: true,
            keys: record
                .get("fido2HmacCredential")
                .and_then(serde_json::Value::as_array)
                .map_or(0, Vec::len),
            expiry: Some(expiry),
        }
    }
}

pub(crate) fn now() -> std::time::Duration {
    derisk_sys::time::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
}

/// What a running job sends back.
enum Event {
    Line(String),
    Done(Result<(), String>),
}

/// A job running on its worker thread.
pub(crate) struct Running {
    label: &'static str,
    events: mpsc::Receiver<Event>,
    /// The latest line worth showing.
    last: Option<String>,
}

impl std::fmt::Debug for Running {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Running")
            .field("label", &self.label)
            .finish()
    }
}

impl Running {
    /// What the status line says while it runs: its latest line, or what
    /// it is.
    pub(crate) fn shown(&self) -> &str {
        self.last.as_deref().unwrap_or(self.label)
    }

    /// Takes the lines printed since the last frame. Once the job is done,
    /// returns the status line and whether it reports a failure: the job's
    /// last line, which is homectl's or fprintd's reason, or its exit.
    pub(crate) fn poll(&mut self) -> Option<(String, bool)> {
        while let Ok(event) = self.events.try_recv() {
            match event {
                Event::Line(line) => {
                    let shown = enroll_message(&line).map(str::to_owned).or_else(|| {
                        // homectl's own lines, minus its log prefixes.
                        let line = line.trim();
                        (!line.is_empty() && !line.starts_with("Enrolling "))
                            .then(|| line.to_owned())
                    });
                    if shown.is_some() {
                        self.last = shown;
                    }
                }
                Event::Done(result) => {
                    let last = self.last.take();
                    return Some(match result {
                        Ok(()) => (format!("{}: done", self.label), false),
                        Err(e) => (last.unwrap_or(e), true),
                    });
                }
            }
        }
        None
    }
}

/// Runs `job` on a worker thread, reading what it prints as it comes.
///
/// homectl reads secrets from its environment once. When homed refuses the
/// one it was given (a new password its quality check rejects), homectl asks
/// for another, and with no terminal it asks a password agent with no time
/// limit; nothing on the desktop answers those, so the job would never end.
/// While it runs, every question it asks is answered "cancel", and homectl
/// exits with homed's reason as its last line.
pub(crate) fn spawn(job: Job) -> Running {
    let (tx, events) = mpsc::channel();
    let label = job.label;
    derisk_sys::thread::detach(move || {
        let child = Command::new(&job.argv[0])
            .args(&job.argv[1..])
            .envs(job.env.iter().map(|(k, v)| (k, v)))
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn();
        let mut child = match child {
            Ok(child) => child,
            Err(e) => {
                let _ = tx.send(Event::Done(Err(format!("cannot run {}: {e}", job.argv[0]))));
                return;
            }
        };
        let pid = child.id();
        let done = std::sync::atomic::AtomicBool::new(false);
        let finished = std::thread::scope(|scope| {
            // stderr carries homectl's messages ("Please confirm presence on
            // security token"), stdout fprintd's; both are read as they come.
            if let Some(err) = child.stderr.take() {
                let tx = tx.clone();
                scope.spawn(move || {
                    for line in BufReader::new(err).lines().map_while(Result::ok) {
                        let _ = tx.send(Event::Line(line));
                    }
                });
            }
            scope.spawn(|| {
                while !done.load(std::sync::atomic::Ordering::Relaxed) {
                    cancel_questions(pid);
                    std::thread::sleep(std::time::Duration::from_millis(250));
                }
            });
            if let Some(out) = child.stdout.take() {
                for line in BufReader::new(out).lines().map_while(Result::ok) {
                    let _ = tx.send(Event::Line(line));
                }
            }
            let finished = child.wait();
            done.store(true, std::sync::atomic::Ordering::Relaxed);
            finished
        });
        let done = match finished {
            Ok(status) if status.success() => Ok(()),
            Ok(status) => Err(format!("{} failed ({status})", job.argv[0])),
            Err(e) => Err(e.to_string()),
        };
        let _ = tx.send(Event::Done(done));
    });
    Running {
        label,
        events,
        last: None,
    }
}

/// Answers "cancel" to each password question process `pid` is waiting on,
/// in the system's agent directory and the user's own
/// ([`derisk_install::account::ask_socket`]).
#[cfg(unix)]
fn cancel_questions(pid: u32) {
    use derisk_install::account;
    let user = derisk_sys::env::var_os("XDG_RUNTIME_DIR")
        .map(|dir| std::path::PathBuf::from(dir).join("systemd/ask-password"));
    let dirs = std::iter::once(std::path::PathBuf::from(account::ASK_PASSWORD_DIR)).chain(user);
    for dir in dirs {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            if !entry.file_name().as_encoded_bytes().starts_with(b"ask.") {
                continue;
            }
            let Ok(ask) = std::fs::read_to_string(entry.path()) else {
                continue;
            };
            if let Some(socket) = account::ask_socket(&ask, pid) {
                let _ = std::os::unix::net::UnixDatagram::unbound()
                    .and_then(|s| s.send_to(account::ASK_CANCEL, &socket));
            }
        }
    }
}

/// A browser page runs no commands, so nothing ever asks.
#[cfg(not(unix))]
fn cancel_questions(_pid: u32) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secrets_go_in_the_environment() {
        let job = change_password("ada", &"o".repeat(6), &"n".repeat(6));
        assert_eq!(job.argv, ["homectl", "passwd", "ada"]);
        assert!(job.argv.iter().all(|a| !a.contains("oooooo")));
        assert_eq!(job.env[1], ("NEWPASSWORD".to_owned(), "n".repeat(6)));

        let key = set_up_key("ada", &"p".repeat(6), "");
        assert_eq!(
            key.argv,
            [
                "homectl",
                "update",
                "ada",
                "--fido2-device=auto",
                "--no-ask-password"
            ]
        );
        assert_eq!(key.env.len(), 1, "no PIN, no PIN variable");
        // Built rather than written out, like the password above: a
        // literal passed as a password reads to CodeQL as a real one.
        let (password, pin) = ("x".repeat(8), "1".repeat(4));
        assert_eq!(set_up_key("ada", &password, &pin).env[1].0, "PIN");
        assert_eq!(remove_keys("ada", &password).argv[3], "--fido2-device=");
    }

    #[test]
    fn fprintd_list_is_read() {
        let enrolled = "found 1 devices\nDevice at /net/reactivated/Fprint/Device/0\n\
                        Using device /net/reactivated/Fprint/Device/0\n\
                        Fingerprints for user ada on Synaptics (press):\n \
                        - #0: right-index-finger\n - #1: left-thumb\n";
        assert_eq!(
            parse_fprintd_list(enrolled),
            Reader::Enrolled(vec!["right-index-finger".into(), "left-thumb".into()])
        );
        let none = "found 1 devices\nDevice at /net/reactivated/Fprint/Device/0\n\
                    User ada has no fingers enrolled for Synaptics.\n";
        assert_eq!(parse_fprintd_list(none), Reader::Enrolled(Vec::new()));
        assert_eq!(parse_fprintd_list("No devices available\n"), Reader::None);
        assert_eq!(parse_fprintd_list(""), Reader::None);
        assert_eq!(finger_label("left-thumb"), "Left thumb");
    }

    #[test]
    fn enroll_lines_become_instructions() {
        assert_eq!(enroll_message("Enrolling right-index-finger finger."), None);
        assert_eq!(
            enroll_message("Enroll result: enroll-stage-passed"),
            Some("Got it. Lift your finger and place it again.")
        );
        assert_eq!(
            enroll_message("Enroll result: enroll-completed"),
            Some("Fingerprint added.")
        );
        assert_eq!(
            enroll_message("Enroll result: something-new"),
            Some("The fingerprint could not be added.")
        );
    }

    #[test]
    fn records_say_when_the_password_expires() {
        let record = format!(
            r#"{{"userName":"ada","passwordChangeMaxUSec":{},"lastPasswordChangeUSec":{},"fido2HmacCredential":["a","b"]}}"#,
            10 * DAY_USEC,
            100 * DAY_USEC
        );
        let at = |day: u64| Account::parse(&record, day * DAY_USEC);
        assert_eq!(at(100).expiry, Some(Expiry::InDays(10)));
        assert_eq!(at(109).expiry, Some(Expiry::InDays(1)));
        assert_eq!(at(110).expiry, Some(Expiry::Expired));
        assert_eq!(at(100).keys, 2);
        assert!(at(100).homed);
        let plain = Account::parse(r#"{"userName":"ada"}"#, 0);
        assert_eq!(plain.expiry, Some(Expiry::Never));
        assert_eq!(Account::parse("", 0), Account::default());
    }
}
