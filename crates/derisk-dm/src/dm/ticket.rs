//! The first login after first-boot setup, from the ticket it left.

use std::{io, path::Path};

use derisk_login::greetd::{self, AuthMessageType, Request, Response};
use tracing::{error, info};

use super::{Options, round::Pending};
use crate::greeter as greeter_command;
use crate::pam::{self, Auth};

/// The login first-boot setup's ticket stands for, if it left one and PAM
/// takes its password: authenticated through the same service as the login
/// screen, so a homed home area is unlocked as usual, with the session the
/// greeter would have started. Anything less, and the login screen asks.
pub(super) fn first_login(options: &Options, vt: u32) -> Option<Pending> {
    let ticket = derisk_setup::first_login::take(Path::new(derisk_setup::first_login::PATH), 0)?;
    let Some((cmd, env)) = greeter_command::session_of(&options.greeter) else {
        error!("first-boot setup left a login, but the greeter's command names no session");
        return None;
    };
    let auth = pam::authenticate(
        &options.service,
        &ticket.user,
        Some(vt),
        // Setup made the password a minute ago; if the policy disagrees,
        // the login screen is where it gets changed.
        pam::Expired::Change,
        Box::new(Scripted::new(&ticket)),
    );
    match auth {
        Auth::Ok(pam) => {
            info!("logging in the account first-boot setup made");
            Some(Pending {
                pam,
                username: ticket.user.clone(),
                start: Some((cmd, env)),
            })
        }
        _ => {
            error!("first-boot setup's login was refused; showing the login screen");
            None
        }
    }
}

/// PAM's conversation answered from a first-login ticket, with no one at
/// the screen: the password for the first secret prompt and the user name
/// for a visible one, nothing for anything else. A second secret prompt
/// (a new password, a security key's PIN) gets no answer, so PAM fails
/// and the login screen asks instead.
///
/// It speaks greetd's protocol as the greeter would, so [`pam::authenticate`]
/// runs unchanged, and without a thread: the display manager forks
/// sessions, which is only safe while it is single-threaded.
struct Scripted {
    user: String,
    password: Option<String>,
    /// What PAM's side wrote, until a whole message is in.
    written: Vec<u8>,
    /// The answers, waiting to be read.
    answers: Vec<u8>,
}

impl Scripted {
    fn new(ticket: &derisk_setup::first_login::Ticket) -> Self {
        Self {
            user: ticket.user.clone(),
            password: Some(ticket.password().to_owned()),
            written: Vec::new(),
            answers: Vec::new(),
        }
    }

    /// Answers every whole message written so far.
    fn answer(&mut self) {
        while self.written.len() >= 4 {
            let len = u32::from_ne_bytes([
                self.written[0],
                self.written[1],
                self.written[2],
                self.written[3],
            ]) as usize;
            if self.written.len() < 4 + len {
                return;
            }
            let frame: Vec<u8> = self.written.drain(..4 + len).collect();
            let Ok(Response::AuthMessage {
                auth_message_type, ..
            }) = greetd::read_response(&mut frame.as_slice())
            else {
                continue;
            };
            let response = match auth_message_type {
                AuthMessageType::Secret => self.password.take(),
                AuthMessageType::Visible => Some(self.user.clone()),
                AuthMessageType::Info | AuthMessageType::Error => None,
            };
            let request = Request::PostAuthMessageResponse { response };
            let _ = greetd::write_request(&mut self.answers, &request);
        }
    }
}

impl io::Write for Scripted {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.written.extend_from_slice(buf);
        self.answer();
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl io::Read for Scripted {
    // Nothing left to read is the end: PAM then sees the other side gone.
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = buf.len().min(self.answers.len());
        buf[..n].copy_from_slice(&self.answers[..n]);
        self.answers[..n].fill(0);
        self.answers.drain(..n);
        Ok(n)
    }
}

impl Drop for Scripted {
    fn drop(&mut self) {
        self.answers.fill(0);
        self.written.fill(0);
        if let Some(password) = self.password.take() {
            let mut bytes = password.into_bytes();
            bytes.fill(0);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn a_ticket_answers_the_password_once_and_nothing_else() {
        let path = std::env::temp_dir().join(format!("derisk-dm-ticket-{}", std::process::id()));
        let _ = fs::remove_file(&path);
        derisk_setup::first_login::write(&path, "ada", "correct horse").unwrap();
        let ticket = derisk_setup::first_login::take(&path, unsafe { libc::geteuid() }).unwrap();
        let mut channel = Scripted::new(&ticket);
        let mut ask = |kind, text: &str| {
            let message = Response::AuthMessage {
                auth_message_type: kind,
                auth_message: text.into(),
            };
            greetd::write_response(&mut channel, &message).unwrap();
            match greetd::read_request(&mut channel).unwrap() {
                Request::PostAuthMessageResponse { response } => response,
                other => panic!("{other:?}"),
            }
        };
        assert_eq!(ask(AuthMessageType::Visible, "login:"), Some("ada".into()));
        assert_eq!(ask(AuthMessageType::Info, "Welcome"), None);
        assert_eq!(
            ask(AuthMessageType::Secret, "Password:"),
            Some("correct horse".into())
        );
        // A second secret (a new password, a PIN) is someone else's to give.
        assert_eq!(ask(AuthMessageType::Secret, "New password:"), None);
    }
}
