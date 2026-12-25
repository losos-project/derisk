//! Fingerprints: fprintd's commands and what they print.

use super::Job;

/// Enrolls `finger` (fprintd's name, such as `right-index-finger`).
#[must_use]
pub fn enroll(finger: &str) -> Job {
    Job {
        label: "Adding a fingerprint",
        argv: vec!["fprintd-enroll".into(), "-f".into(), finger.into()],
        // Its messages in English, which `enroll_message` reads.
        env: vec![("LC_ALL".into(), "C".into())],
        ..Job::default()
    }
}

/// Deletes all of `user`'s fingerprints.
#[must_use]
pub fn delete_fingerprints(user: &str) -> Job {
    Job {
        label: "Removing fingerprints",
        argv: vec!["fprintd-delete".into(), user.into()],
        ..Job::default()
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
#[must_use]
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
#[must_use]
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
#[must_use]
pub fn enroll_message(line: &str) -> Option<&'static str> {
    // GLib's words when 25 seconds pass without an answer: fprintd gives
    // none until polkit has the person's password.
    if line.trim().ends_with("Timeout was reached") {
        return Some("The password was not typed in time. Try again.");
    }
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

#[cfg(test)]
mod tests {
    use super::*;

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
        assert_eq!(
            enroll_message("EnrollStart failed: Timeout was reached"),
            Some("The password was not typed in time. Try again.")
        );
    }
}
