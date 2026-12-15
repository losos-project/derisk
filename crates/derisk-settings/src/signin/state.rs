//! The Sign-in page's state: what the account has set up, the job
//! running, and the verification code being set up.

use std::process::{Command, Stdio};

use super::{Account, Job, Reader, Running, parse_fprintd_list, spawn};
use crate::totp::{self, Secret};

use super::now;

/// Setting up verification codes: the new secret, until a code from the
/// app proves it was scanned.
pub struct CodeSetup {
    pub(crate) secret: Secret,
    pub(crate) qr: Option<qrcode::QrCode>,
    pub(crate) typed: String,
}

/// A QR code as its modules, for a view to draw.
pub struct Qr {
    /// Modules along a side.
    pub width: usize,
    /// Each module, row by row, true where it is dark.
    pub dark: Vec<bool>,
}

/// A verification code secret being set up.
pub struct Setup {
    /// The secret as the app takes it typed, in groups of four.
    pub key: String,
    /// The same as a QR code, when one could be made.
    pub qr: Option<Qr>,
}

/// The page's state.
#[derive(Default)]
pub struct SigninUi {
    pub(crate) loaded: bool,
    pub(crate) user: String,
    pub(crate) account: Account,
    pub(crate) reader: Option<Reader>,
    pub(crate) codes_on: bool,
    pub(crate) code_setup: Option<CodeSetup>,
    /// Recovery codes, shown once after codes are turned on.
    pub(crate) recovery: Option<Vec<u32>>,
    pub(crate) finger: usize,
    pub(crate) current: String,
    pub(crate) new: String,
    pub(crate) confirm: String,
    pub(crate) key_password: String,
    pub(crate) key_pin: String,
    pub(crate) running: Option<Running>,
    pub(crate) status: Option<(String, bool)>,
}

impl std::fmt::Debug for SigninUi {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // No secrets in debug output.
        f.debug_struct("SigninUi")
            .field("user", &self.user)
            .field("account", &self.account)
            .field("reader", &self.reader)
            .field("codes_on", &self.codes_on)
            .finish_non_exhaustive()
    }
}

/// Empties a field that held a secret, overwriting its bytes first: the
/// buffer keeps its capacity, so the spaces land where the secret was.
pub(crate) fn wipe(text: &mut String) {
    let len = text.len();
    text.clear();
    text.extend(std::iter::repeat_n(' ', len));
    text.clear();
}

impl SigninUi {
    /// Reads where everything stands; again after each job.
    pub(crate) fn load(&mut self) {
        self.loaded = true;
        self.user = derisk_sys::env::var("USER").unwrap_or_default();
        let output = |argv: &[&str]| {
            Command::new(argv[0])
                .args(&argv[1..])
                .stderr(Stdio::null())
                .output()
                .map(|out| String::from_utf8_lossy(&out.stdout).into_owned())
                .unwrap_or_default()
        };
        let now_usec = u64::try_from(now().as_micros()).unwrap_or(u64::MAX);
        self.account = Account::parse(
            &output(&[
                "homectl",
                "inspect",
                &self.user,
                "--json=short",
                "--no-pager",
            ]),
            now_usec,
        );
        self.reader = Some(parse_fprintd_list(&output(&["fprintd-list", &self.user])));
        self.codes_on = totp::file_path().is_some_and(derisk_sys::fs::exists);
    }

    pub(crate) fn run(&mut self, job: Job) {
        self.status = None;
        self.running = Some(spawn(job));
    }

    pub(crate) fn poll(&mut self) {
        let Some(running) = &mut self.running else {
            return;
        };
        if let Some(result) = running.poll() {
            self.status = Some(result);
            self.running = None;
            self.load();
        }
    }
}

pub(crate) fn turn_codes_on(state: &mut SigninUi, secret: &Secret) {
    let result = totp::recovery_codes().and_then(|recovery| {
        let path = totp::file_path().ok_or_else(|| std::io::Error::other("HOME is not set"))?;
        totp::write_file(&path, &totp::file_text(secret, &recovery))?;
        Ok(recovery)
    });
    match result {
        Ok(recovery) => {
            state.recovery = Some(recovery);
            state.status = Some(("Verification codes are on".into(), false));
        }
        Err(e) => state.status = Some((format!("Could not turn codes on: {e}"), true)),
    }
    state.code_setup = None;
    state.codes_on = totp::file_path().is_some_and(derisk_sys::fs::exists);
}

pub(crate) fn start_codes(state: &mut SigninUi) {
    match Secret::generate() {
        Ok(secret) => {
            let host = derisk_sys::fs::read_to_string("/etc/hostname")
                .map(|h| h.trim().to_owned())
                .unwrap_or_default();
            let issuer = if host.is_empty() {
                "LosOS".to_owned()
            } else {
                format!("LosOS on {host}")
            };
            let uri = secret.uri(&state.user, &issuer);
            let qr = qrcode::QrCode::new(uri.as_bytes()).ok();
            state.code_setup = Some(CodeSetup {
                secret,
                qr,
                typed: String::new(),
            });
        }
        Err(e) => state.status = Some((format!("No random source: {e}"), true)),
    }
}
