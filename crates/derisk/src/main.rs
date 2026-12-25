//! `derisk` command-line entry point.
//!
//! `derisk session` (built with the `host` feature) runs the desktop as a
//! Smithay compositor. The other commands run the shell headless: windows
//! announced by agents or the demo are simulated, while systemd effects
//! (launching apps as units, session operations) can be executed for real.

#[cfg(feature = "host")]
mod ask;
#[cfg(feature = "host")]
mod auth;
#[cfg(feature = "host")]
mod box_search;
mod cli;
#[cfg(feature = "host")]
mod computer;
#[cfg(feature = "host")]
mod dm;
#[cfg(feature = "host")]
mod file_search;
#[cfg(feature = "host")]
mod firstboot;
#[cfg(feature = "host")]
mod focus;
#[cfg(feature = "host")]
mod greeter;
#[cfg(feature = "host")]
mod host;
#[cfg(feature = "host")]
mod installer;
#[cfg(feature = "host")]
mod machines;
#[cfg(feature = "host")]
mod notifications;
#[cfg(feature = "host")]
mod pam;
#[cfg(feature = "host")]
mod polkit_agent;
#[cfg(feature = "host")]
mod power;

// The host's modules name these by `crate::`.
#[cfg(feature = "host")]
use derisk::{ipc, systemd};

use cli::{
    agent, client, headless, hosted, logging,
    usage::{USAGE, report, usage},
};

// derisk is the display manager, the compositor and every core app in one
// process, holding the login screen's password and whatever the apps open, so
// its heap is the one most worth hardening. Under LosOS this is the same
// library /etc/ld.so.preload already loads; the binding adds sized frees.
#[cfg(feature = "hardened-malloc")]
#[global_allocator]
static GLOBAL: mcsapi_hardened_malloc::HardenedMalloc = mcsapi_hardened_malloc::HardenedMalloc;

fn main() -> miette::Result<()> {
    logging::start();
    // The usage text in a report's help is laid out in columns already;
    // miette's wrapping at 80 columns would break them.
    miette::set_hook(Box::new(|_| {
        Box::new(miette::MietteHandlerOpts::new().wrap_lines(false).build())
    }))
    .ok();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("session") => hosted::session(&args[1..]),
        Some("greeter") => hosted::greeter(&args[1..]),
        Some("display-manager") => hosted::display_manager(&args[1..]),
        Some("auth") => hosted::auth(&args[1..]),
        Some("setup") => hosted::setup(&args[1..]),
        Some("installer") => hosted::installer(&args[1..]),
        Some("demo") => headless::demo(),
        Some("ask") => headless::ask(&args[1..].join(" ")),
        Some("do") => client::send(
            &serde_json::json!({"method": "ask", "text": args[1..].join(" ")}).to_string(),
        ),
        Some("launch") => client::launch(&args[1..]),
        Some("send") => client::send(&args[1..].join(" ")),
        Some("choose") => client::choose(&args[1..]),
        Some("agent") => agent::agent(&args[1..]),
        Some("mcp") => client::mcp(),
        Some("-h" | "--help" | "help") | None => {
            print!("{USAGE}");
            Ok(())
        }
        Some(other) => Err(usage(format!("unknown command: {other}"))),
    };
    // An error exits with status 1, as before; miette prints the report.
    result.map_err(report)
}
