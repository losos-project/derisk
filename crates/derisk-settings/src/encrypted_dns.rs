//! Encrypted DNS, on the Network page: whether this computer looks names up
//! over DNS over HTTPS and DNS over TLS, and how strictly.
//!
//! It is LosOS's ad blocker's, not derisk's: `losos-adblock encrypted-dns
//! status` says where it stands, and starting
//! `losos-adblock-encrypted-dns@on.service`, `@strict` or `@off` sets it,
//! after polkit asks an administrator, as for any unit started by hand
//! (LosOS's nixos/modules/adblock.nix, docs/adblock.md). A system without
//! the command has no such setting, and the page shows nothing of it.
//!
//! Both run on a worker thread, so a slow polkit prompt never holds a
//! frame.

use mcsapi_ui::{Theme, egui};

pub mod state;

use state::EncryptedDnsUi;

/// The command that says where encrypted DNS stands.
pub const STATUS_ARGV: [&str; 3] = ["losos-adblock", "encrypted-dns", "status"];

/// What encrypted DNS is set to.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Mode {
    /// Names over HTTPS or TLS, except while a captive portal is in the way.
    On,
    /// Names over HTTPS or TLS, or not at all.
    Strict,
    /// Names to the network's own server in plain text.
    Off,
}

impl Mode {
    fn word(self) -> &'static str {
        match self {
            Mode::On => "on",
            Mode::Strict => "strict",
            Mode::Off => "off",
        }
    }

    /// The mode's label in the Settings app.
    pub fn label(self) -> &'static str {
        match self {
            Mode::On => "On",
            Mode::Strict => "Strict",
            Mode::Off => "Off",
        }
    }
}

/// The command that sets it.
pub fn set_argv(mode: Mode) -> [String; 3] {
    [
        "systemctl".into(),
        "start".into(),
        format!("losos-adblock-encrypted-dns@{}.service", mode.word()),
    ]
}

/// Where encrypted DNS stands.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Status {
    /// What it is set to.
    pub mode: Mode,
    /// Off because schizo mode or an edge's tunnel decides where names go.
    pub forced: bool,
    /// The servers it asks, as their URLs.
    pub servers: Vec<String>,
}

/// Reads `losos-adblock encrypted-dns status`: the mode on the first line,
/// then the servers (`URL at [addresses]`), or why it is off.
pub fn parse_status(out: &str) -> Option<Status> {
    let mut lines = out.lines();
    let mode = match lines.next()?.trim() {
        "on" => Mode::On,
        "strict" => Mode::Strict,
        "off" => Mode::Off,
        _ => return None,
    };
    let mut forced = false;
    let mut servers = Vec::new();
    for line in lines {
        if line.starts_with("forced") {
            forced = true;
        } else if let Some(url) = line.split_whitespace().next() {
            servers.push(url.to_owned());
        }
    }
    Some(Status {
        mode,
        forced,
        servers,
    })
}

/// The line under the choice.
pub fn describe(status: &Status) -> String {
    let servers = if status.servers.is_empty() {
        "no server".to_owned()
    } else {
        status.servers.join(", ")
    };
    match (status.mode, status.forced) {
        (_, true) => "Set aside while schizo mode or an edge decides where names go.".into(),
        (Mode::On, _) => format!(
            "Names go to {servers}, encrypted. Behind a hotel's or a train's sign-in page they go to the network's server until you are signed in."
        ),
        (Mode::Strict, _) => format!(
            "Names go to {servers}, encrypted, or not at all. Wi-Fi with a sign-in page may not open its page."
        ),
        (Mode::Off, _) => "Names go to the network's own server, which sees every one.".into(),
    }
}

/// The section; nothing on a system without encrypted DNS.
pub(crate) fn section(ui: &mut egui::Ui, state: &mut EncryptedDnsUi, theme: &Theme) {
    // The Network page repaints twice a second while shown, which is what
    // notices the worker's answers.
    state.poll();
    let status = match &state.status {
        None | Some(None) => return,
        Some(Some(status)) => status.clone(),
    };
    let tokens = mcsapi_components::Tokens::current(ui.ctx());

    ui.label(
        egui::RichText::new("Encrypted DNS")
            .strong()
            .color(theme.foreground),
    );
    ui.label(crate::layout::note(
        &tokens,
        "Looks names up over DNS over HTTPS or TLS, so the network and its provider see neither the names nor a chance to answer for the server. Changing it asks for an administrator's password.",
    ));
    let pending = state.switching.as_ref().map(|(mode, _)| *mode);
    let mut mode = pending.unwrap_or(status.mode);
    ui.add_enabled_ui(pending.is_none() && !status.forced, |ui| {
        ui.horizontal_wrapped(|ui| {
            for choice in [Mode::On, Mode::Strict, Mode::Off] {
                ui.selectable_value(&mut mode, choice, choice.label());
            }
        });
    });
    if pending.is_none() && mode != status.mode {
        state.switch(mode);
    }
    if pending.is_some() {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label("Changing encrypted DNS…");
        });
    } else {
        ui.label(crate::layout::note(&tokens, &describe(&status)));
    }
    if let Some(error) = &state.error {
        ui.label(egui::RichText::new(error).color(egui::Color32::from_rgb(248, 113, 113)));
    }
    ui.add_space(16.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_status() {
        let status = parse_status(
            "on\nhttps://dns.quad9.net/dns-query at [9.9.9.9:443]\ntls://dns.mullvad.net at [194.242.2.2:853]\n",
        )
        .unwrap();
        assert_eq!(
            status,
            Status {
                mode: Mode::On,
                forced: false,
                servers: vec![
                    "https://dns.quad9.net/dns-query".into(),
                    "tls://dns.mullvad.net".into()
                ],
            }
        );
        let forced = parse_status("off\nforced to /run/losos-adblock/upstreams\n").unwrap();
        assert!(forced.forced);
        assert!(forced.servers.is_empty());
        assert_eq!(parse_status("strict\n").unwrap().mode, Mode::Strict);
        assert_eq!(parse_status("usage: …"), None);
    }

    #[test]
    fn says_where_names_go() {
        let mut status = parse_status("strict\ntls://dns.example at [192.0.2.1:853]").unwrap();
        assert!(describe(&status).contains("tls://dns.example"));
        assert!(describe(&status).contains("or not at all"));
        status.forced = true;
        assert!(describe(&status).contains("schizo"));
        status = parse_status("off").unwrap();
        assert!(describe(&status).contains("sees every one"));
    }

    #[test]
    fn is_set_through_its_unit() {
        assert_eq!(
            set_argv(Mode::Strict),
            [
                "systemctl",
                "start",
                "losos-adblock-encrypted-dns@strict.service"
            ]
        );
        assert_eq!(
            set_argv(Mode::Off),
            [
                "systemctl",
                "start",
                "losos-adblock-encrypted-dns@off.service"
            ]
        );
    }
}
