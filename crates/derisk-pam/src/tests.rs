//! Transactions with the system's own libpam, on services in a directory of
//! the test's, and the conversation function called as a module calls it.

mod conversation;
mod transaction;

use std::{ffi::CString, fs, os::unix::ffi::OsStrExt, path::PathBuf};

use crate::{Conversation, Error, Style, Transaction, Zeroizing, ffi::pam_start_confdir};

/// Answers with what it was given, and remembers what it was asked.
#[derive(Debug, Default)]
struct Script {
    answers: Vec<&'static str>,
    asked: Vec<(Style, String)>,
}

impl Script {
    /// Gives `answers` in order, and then no answer.
    fn of(answers: &[&'static str]) -> Self {
        Self {
            answers: answers.iter().rev().copied().collect(),
            asked: Vec::new(),
        }
    }
}

impl Conversation for Script {
    fn ask(&mut self, style: Style, text: &str) -> Option<Zeroizing<String>> {
        self.asked.push((style, text.to_owned()));
        let answer = self.answers.pop()?;
        assert_ne!(answer, "panic", "the conversation was told to panic");
        Some(Zeroizing::new(answer.to_owned()))
    }
}

/// A directory with one PAM service, `test`. It is not offered outside the
/// tests: a service's file names libraries to load, so a safe function that
/// took one from anywhere would not be safe.
struct Service(PathBuf);

impl Service {
    fn new(name: &str, lines: &str) -> Self {
        let path = std::env::temp_dir().join(format!("derisk-pam-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir(&path).unwrap();
        fs::write(path.join("test"), lines).unwrap();
        Self(path)
    }

    fn start<C: Conversation>(&self, conversation: C) -> Result<Transaction<C>, Error> {
        let directory = CString::new(self.0.as_os_str().as_bytes()).unwrap();
        Transaction::open(conversation, |pam_conversation, handle| {
            // SAFETY: C strings, and what `open` gives lives for the call.
            unsafe {
                pam_start_confdir(
                    c"test".as_ptr(),
                    c"root".as_ptr(),
                    pam_conversation,
                    directory.as_ptr(),
                    handle,
                )
            }
        })
    }
}

impl Drop for Service {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
