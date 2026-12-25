//! Where log lines go.

use std::io::{self, IsTerminal};

use derisk_actions::systemd;
use tracing_subscriber::{EnvFilter, layer::SubscriberExt, util::SubscriberInitExt};

/// Sends `tracing` events to journald, with their fields, when the journal
/// is there to take them (under systemd, or on any host running it), and to
/// stderr otherwise. `RUST_LOG` picks what is logged: `info` and up when it
/// is unset or does not parse.
pub fn start() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    // `layer()` fails when nothing listens on the journal socket. With
    // JOURNAL_STREAM set and no socket, stderr is the journal anyway.
    let journald = tracing_journald::layer().ok().map(|layer| {
        layer
            // Fields keep the names the hand-written logger gave them
            // (DERISK_EFFECT), not tracing-journald's default `F` prefix.
            .with_field_prefix(None)
            // Every unit derisk starts is `app-derisk-...`; its own lines
            // keep the identifier they had, whatever argv[0] says.
            .with_syslog_identifier(systemd::LAUNCHER.to_owned())
            // `info!` is informational (6), as most of these lines were
            // before, not tracing-journald's default of notice (5); debug
            // drops to 7 with it.
            .with_priority_mappings(tracing_journald::PriorityMappings {
                info: tracing_journald::Priority::Informational,
                debug: tracing_journald::Priority::Debug,
                ..tracing_journald::PriorityMappings::new()
            })
    });
    let stderr = journald.is_none().then(|| {
        tracing_subscriber::fmt::layer()
            // stdout is program output here: JSON answers, the demo and the
            // agent protocol on stdio.
            .with_writer(io::stderr)
            // No colour escapes in a pipe or a log file.
            .with_ansi(io::stderr().is_terminal())
    });
    tracing_subscriber::registry()
        .with(filter)
        .with(journald)
        .with(stderr)
        .init();
}
