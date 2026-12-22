//! The System page: the release cadence updates follow, the security report,
//! Secure Boot's setup and the factory reset.
//!
//! None is derisk's own setting. The cadence is LosOS's: which of its
//! releases, nightly, weekly, monthly or yearly, the machine updates to.
//! `losos-update-channel` prints it, and starting
//! `losos-update-channel@<cadence>.service` changes it, after polkit asks
//! an administrator, as for any unit started by hand. A system without that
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

use std::process::{Command, Stdio};

mod actions;
pub mod state;

use serde_json::Value;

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

/// One release cadence LosOS publishes, as `losos-update-channel` names it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Cadence {
    /// The name `losos-update-channel` and its unit take.
    pub id: &'static str,
    /// What the page calls it.
    pub name: &'static str,
    /// One line on how often it brings an update.
    pub detail: &'static str,
}

/// Every cadence, fastest first.
pub const CADENCES: [Cadence; 4] = [
    Cadence {
        id: "nightly",
        name: "Nightly",
        detail: "Every build that passes its checks, often more than once a day.",
    },
    Cadence {
        id: "weekly",
        name: "Weekly",
        detail: "One release each week, out on Monday.",
    },
    Cadence {
        id: "monthly",
        name: "Monthly",
        detail: "One release each month, out on the 1st.",
    },
    Cadence {
        id: "yearly",
        name: "Yearly",
        detail: "One release each year, out on 1 January. The release GitHub shows as latest.",
    },
];

/// The command that prints the cadence this machine follows.
pub const CADENCE_ARGV: [&str; 1] = ["losos-update-channel"];

/// The command that makes the machine follow `cadence`.
pub fn set_cadence_argv(cadence: &str) -> [String; 3] {
    [
        "systemctl".into(),
        "start".into(),
        format!("losos-update-channel@{cadence}.service"),
    ]
}

/// Reads `losos-update-channel`'s answer: the cadence's name on one line.
pub fn parse_cadence(out: &str) -> Option<&'static str> {
    let name = out.lines().next()?.trim();
    CADENCES.iter().find(|c| c.id == name).map(|c| c.id)
}

/// Where LosOS's key stands in shim's MOK list.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Key {
    /// Not there, and not asked for.
    Missing,
    /// Asked for: MokManager enrolls it at the next start.
    Requested,
    /// There: shim starts what the key signed.
    Enrolled,
}

/// Where Secure Boot stands, as `losos-secure-boot` prints it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SecureBoot {
    /// Whether the firmware enforces it.
    pub on: bool,
    /// Where LosOS's key stands.
    pub key: Key,
    /// The code MokManager asks for, while a request is waiting and this
    /// start made it.
    pub code: Option<String>,
}

/// The command that says where Secure Boot stands.
pub const SECURE_BOOT_ARGV: [&str; 1] = ["losos-secure-boot"];

/// The command that asks shim to enroll LosOS's key at the next start.
pub const ENROLL_ARGV: [&str; 3] = ["systemctl", "start", "losos-secure-boot-enroll.service"];

/// The command that takes that request back.
pub const CANCEL_ARGV: [&str; 3] = ["systemctl", "start", "losos-secure-boot-cancel.service"];

/// The command that restarts the machine.
pub const RESTART_ARGV: [&str; 2] = ["systemctl", "reboot"];

/// The command that restarts into the firmware's own settings.
pub const FIRMWARE_ARGV: [&str; 3] = ["systemctl", "reboot", "--firmware-setup"];

/// Reads `losos-secure-boot`'s line: `{"secure_boot": …, "key": …, "code": …}`.
pub fn parse_secure_boot(json: &str) -> Option<SecureBoot> {
    let v: Value = serde_json::from_str(json.trim()).ok()?;
    let key = match v.get("key")?.as_str()? {
        "missing" => Key::Missing,
        "requested" => Key::Requested,
        "enrolled" => Key::Enrolled,
        _ => return None,
    };
    Some(SecureBoot {
        on: v.get("secure_boot")?.as_bool()?,
        key,
        code: v.get("code").and_then(Value::as_str).map(str::to_owned),
    })
}

/// systemd's factory reset Varlink socket.
const FACTORY_RESET: &str = "/run/systemd/io.systemd.FactoryReset";

/// The command that asks for a factory reset, and restarts.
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
    stdout(&[
        "varlinkctl",
        "call",
        "--json=short",
        FACTORY_RESET,
        &format!("io.systemd.FactoryReset.{method}"),
        "{}",
    ])
    .unwrap_or_default()
}

fn stdout(argv: &[&str]) -> Result<String, String> {
    let out = Command::new(argv[0])
        .args(&argv[1..])
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("cannot run {}: {e}", argv[0]))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        let err = String::from_utf8_lossy(&out.stderr);
        Err(err
            .lines()
            .rev()
            .find(|l| !l.trim().is_empty())
            .map_or_else(|| format!("{} failed", argv[0]), |l| l.trim().to_owned()))
    }
}

/// Opens the documentation of how Secure Boot works on LosOS.
pub fn open_secure_boot_docs() {
    let _ = mcsapi_ui::Docs::from_env().open(&mcsapi_ui::DocLink::new("secure-boot"));
}

/// What MokManager shows, step by step, once a request is waiting. Its
/// menus are in English whatever the desktop's language, so the names are
/// quoted as it shows them.
pub fn mok_steps(code: &str) -> [String; 4] {
    [
        "Restart this machine.".into(),
        "A blue screen says \"Press any key to perform MOK management\". Press any key.".into(),
        "Choose \"Enroll MOK\", then \"Continue\", then \"Yes\".".into(),
        format!("Type {code}, press Enter, then choose \"Reboot\"."),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cadence_is_one_settings_knows() {
        assert_eq!(parse_cadence("weekly\n"), Some("weekly"));
        assert_eq!(parse_cadence("yearly"), Some("yearly"));
        assert_eq!(parse_cadence("hourly\n"), None);
        assert_eq!(parse_cadence(""), None);
    }

    #[test]
    fn secure_boot_reads_losos_secure_boot() {
        assert_eq!(
            parse_secure_boot(r#"{"secure_boot":false,"key":"requested","code":"01234567"}"#),
            Some(SecureBoot {
                on: false,
                key: Key::Requested,
                code: Some("01234567".into()),
            })
        );
        assert_eq!(
            parse_secure_boot("{\"secure_boot\":true,\"key\":\"enrolled\",\"code\":null}\n"),
            Some(SecureBoot {
                on: true,
                key: Key::Enrolled,
                code: None,
            })
        );
        assert_eq!(
            parse_secure_boot(r#"{"secure_boot":false,"key":"lost"}"#),
            None
        );
        assert_eq!(parse_secure_boot(""), None);
    }

    #[test]
    fn the_steps_name_the_code() {
        assert!(mok_steps("01234567")[3].contains("01234567"));
    }

    #[test]
    fn a_cadence_is_set_through_its_unit() {
        assert_eq!(
            set_cadence_argv("monthly"),
            ["systemctl", "start", "losos-update-channel@monthly.service"]
        );
    }
}
