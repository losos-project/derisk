//! The System page: the release cadence updates follow, the security report,
//! Secure Boot's setup and the factory reset.
//!
//! None is derisk's own setting. The cadence is LosOS's: which of its
//! releases, nightly, weekly, monthly or yearly, the machine updates to.
//! `losos-update-channel` prints it, and starting
//! `losos-update-channel@<cadence>.service` through `losos-system` changes
//! it, after an administrator authenticates. A system without that
//! command (another OS, or LosOS updating from a proxy) has no choice to
//! offer, and the page says so. The report is `io.losos.Security1` on
//! the system bus, LosOS's OS-level checks (disk encryption, kernel
//! lockdown, the usual hardening sysctls), each with where it looked; it is
//! asked through `busctl --json`. The factory reset is systemd's: starting
//! `factory-reset.target` asks the firmware to reset on the next boot and
//! restarts, and that boot's systemd-repart empties every partition marked
//! for it, every account and file included. polkit asks an administrator to
//! authenticate first. Whether this machine can be reset at all, and
//! whether a reset is already waiting, come from systemd's Varlink API.
//!
//! Secure Boot is LosOS's too (its docs/secure-boot.md): `losos-secure-boot`
//! says whether the firmware has it on and whether LosOS's key is in shim's
//! MOK list, and `losos-secure-boot-enroll.service` asks shim to enroll it
//! at the next start, behind a code MokManager asks for. Enrolled before
//! Secure Boot is on, the key never makes shim stop with a "Security
//! Violation"; the page walks a person through MokManager and then into the
//! firmware's settings. A release built without the key has no
//! `losos-secure-boot`, and the page says so.
//!
//! Everything runs on a worker thread: the security service is started on
//! demand by the bus, and that takes a moment.

mod actions;
mod cadence;
mod secure_boot;
pub mod state;

use serde_json::Value;

use crate::admin::Program;

pub use cadence::{CADENCE_ARGV, CADENCES, Cadence, parse_cadence, set_cadence_argv};
pub use secure_boot::{
    CANCEL_ARGV, ENROLL_ARGV, FIRMWARE_ARGV, Key, RESTART_ARGV, SECURE_BOOT_ARGV, SecureBoot,
    mok_steps, open_secure_boot_docs, parse_secure_boot,
};

/// One check from the security report.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Check {
    /// One line: what was checked.
    pub summary: String,
    /// What it means, and where it looked.
    pub description: String,
    /// Whether the machine passed.
    pub passed: bool,
}

/// fwupd's `FWUPD_SECURITY_ATTR_FLAG_SUCCESS`, which io.losos.Security1 sets
/// on a check that passed.
const FLAG_SUCCESS: u64 = 1;

/// Reads `busctl --json=short call … GetHostSecurityAttrs`: one `aa{sv}`,
/// each variant as `{"type": …, "data": …}`.
#[must_use]
pub fn parse_report(json: &str) -> Option<Vec<Check>> {
    let reply: Value = serde_json::from_str(json).ok()?;
    let attrs = reply.get("data")?.get(0)?.as_array()?;
    Some(
        attrs
            .iter()
            .map(|attr| {
                let text = |key: &str| {
                    attr.pointer(&format!("/{key}/data"))
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_owned()
                };
                let flags = attr
                    .pointer("/Flags/data")
                    .and_then(Value::as_u64)
                    .unwrap_or(0);
                Check {
                    summary: text("Summary"),
                    description: text("Description"),
                    passed: flags & FLAG_SUCCESS != 0,
                }
            })
            .collect(),
    )
}

/// The command that asks for the report.
pub const REPORT_ARGV: [&str; 8] = [
    "busctl",
    "--system",
    "--json=short",
    "call",
    "io.losos.Security1",
    "/io/losos/Security1",
    "io.losos.Security1",
    "GetHostSecurityAttrs",
];

/// systemd's factory reset Varlink socket.
const FACTORY_RESET: &str = "/run/systemd/io.systemd.FactoryReset";

/// The command that asks for a factory reset, and restarts. systemctl, not
/// `losos-system`: LosOS lets an administrator at the machine start this one
/// unit, and asks for their password every time (its nixos/modules/disk.nix).
pub const RESET_ARGV: [&str; 3] = ["systemctl", "start", "factory-reset.target"];

/// Where the factory reset stands.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Reset {
    /// Whether this machine can ask for one: the request is an EFI
    /// variable, so a machine started by a BIOS cannot.
    pub supported: bool,
    /// systemd's `FactoryResetMode`, such as `unspecified` or `pending`.
    pub mode: String,
}

/// Reads the two Varlink replies, `{"supported": …}` and `{"mode": …}`.
#[must_use]
pub fn parse_reset(can: &str, mode: &str) -> Reset {
    let field = |json: &str, key: &str| {
        serde_json::from_str::<Value>(json)
            .ok()
            .and_then(|v| v.get(key).cloned())
    };
    Reset {
        supported: field(can, "supported").and_then(|v| v.as_bool()) == Some(true),
        mode: field(mode, "mode")
            .and_then(|v| v.as_str().map(str::to_owned))
            .unwrap_or_default(),
    }
}

fn varlink(method: &str) -> String {
    Program::stdout(&[
        "varlinkctl",
        "call",
        "--json=short",
        FACTORY_RESET,
        &format!("io.systemd.FactoryReset.{method}"),
        "{}",
    ])
    .unwrap_or_default()
}
