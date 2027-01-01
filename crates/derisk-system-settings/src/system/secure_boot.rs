//! Secure Boot: where it stands, the commands that set it up and what to do
//! in MokManager.

use derisk_words::t;
use serde_json::Value;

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
pub const ENROLL_ARGV: [&str; 3] = ["losos-system", "start", "losos-secure-boot-enroll.service"];

/// The command that takes that request back.
pub const CANCEL_ARGV: [&str; 3] = ["losos-system", "start", "losos-secure-boot-cancel.service"];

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

/// Opens the documentation of how Secure Boot works on LosOS.
pub fn open_secure_boot_docs() {
    let _ = mcsapi_ui::Docs::from_env().open(&mcsapi_ui::DocLink::new("secure-boot"));
}

/// What MokManager shows, step by step, once a request is waiting. Its
/// menus are in English whatever the desktop's language, so the names are
/// quoted as it shows them.
#[must_use]
pub fn mok_steps(code: &str) -> [String; 4] {
    [
        t!("Restart this machine.").into(),
        t!("A blue screen says \"Press any key to perform MOK management\". Press any key.").into(),
        t!("Choose \"Enroll MOK\", then \"Continue\", then \"Yes\".").into(),
        t!("Type %{code}, press Enter, then choose \"Reboot\".", code),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
