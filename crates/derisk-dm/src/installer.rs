//! `derisk installer -- <backend...>`: the installer, as pages.
//!
//! `derisk-gpui installer` draws it and joins networks; the backend, a program started with
//! the command after `--`, lists disks and installs, speaking the JSON-lines
//! protocol in [`derisk_install::install`]. On LosOS's installer ISO that is
//! `losos-installer serve`.
//!
//! The pages: what is being installed and from where; the network, skipped
//! when a cable already brought the machine online; the disk; whether to ask
//! for a PIN at startup, only when the backend can encrypt on this computer;
//! a last page that names the disk and says it will be erased, with the only
//! red button; the install's steps and output; and Restart.
//!
//! With a PIN, the backend encrypts the installed system's data so that the
//! computer's TPM unlocks it only once the PIN is typed, and hands back a
//! recovery key. The last page shows that key once, with a QR code, and
//! Restart waits until the person says they have kept it: it is the only
//! way in without the PIN, and nothing else has a copy.
//!
//! When an install fails and the backend can send reports (its hello names
//! where), the failed page's button is "Report the problem". That page shows
//! the report exactly as it would be sent, takes a note from the person, and
//! sends it only when they say so: the backend asks GitHub for a sign-in
//! code, the page shows it with a QR code for another device, and once the
//! person approves there the backend files the issue and the page shows its
//! address.

use crate::greeter::bare;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

/// Runs the installer with the backend command `backend`.
///
/// # Errors
/// When `backend` is empty or the pages cannot be shown.
pub fn run(backend: &[String], size: (i32, i32)) -> Result {
    if backend.is_empty() {
        return Err("derisk installer needs the backend's command after `--`".into());
    }
    bare::flow("installer", &[], backend, Some(size), None)
}
