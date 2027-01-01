//! Opens one derisk core app in a GPUI window.

use derisk_gpui_dialogs::Dialog;
use derisk_words::Words;
use std::io::IsTerminal;

use tracing_subscriber::EnvFilter;

/// `derisk-gpui` takes one app ID and, for an app that opens files, a path (for Settings, a page's action name), or the name of a dialog.
#[derive(Debug, thiserror::Error, miette::Diagnostic)]
#[error(
    "usage: derisk-gpui <app-id> [file] | derisk-gpui ask|open-with|print < <question> | derisk-gpui bar | derisk-gpui greeter [--user <name>] [--env KEY=VALUE] -- <session command...> | derisk-gpui pick color|area --image <png> [--app <name>] | derisk-gpui choose < <request>"
)]
#[diagnostic(code(derisk_gpui::usage))]
struct Usage {
    #[help]
    apps: String,
}

/// `derisk-gpui ask`, `pick` or `choose` was given what it cannot read.
#[derive(Debug, thiserror::Error, miette::Diagnostic)]
#[error("derisk-gpui: {0}")]
#[diagnostic(code(derisk_gpui::ask_usage))]
struct AskUsage(String);

fn main() -> miette::Result<()> {
    logging();
    Words::speak_environment();
    let mut args = std::env::args().skip(1).peekable();
    if args.peek().map(String::as_str) == Some(derisk_decode::Decoder::word()) {
        // Settings started this on a picture from the internet.
        return derisk_decode::Decoder::serve().map_err(|error| miette::miette!("{error}"));
    }
    if let Some(dialog) = args.peek().and_then(|word| Dialog::named(word)) {
        let answer = dialog.show(std::io::BufReader::new(std::io::stdin()));
        let answer = answer.map_err(|error| AskUsage(error.to_string()))?;
        if let Some(line) = &answer {
            println!("{line}");
        }
        // Neither a yes nor a no when the person closed it.
        std::process::exit(i32::from(answer.is_none()));
    }
    if args.peek().map(String::as_str) == Some("greeter") {
        let rest: Vec<String> = args.skip(1).collect();
        let options = derisk_login::session::Options::parse(&rest).map_err(AskUsage)?;
        return derisk_gpui_flows::greeter::run(options)
            .map_err(|error| miette::miette!("{error}"));
    }
    if args.peek().map(String::as_str) == Some("bar") {
        // The top bar, a panel the compositor starts (`session --runtime`).
        derisk_gpui_shell::bar::run();
        return Ok(());
    }
    if args.peek().map(String::as_str) == Some("lock") {
        let rest: Vec<String> = args.skip(1).collect();
        let options = derisk_gpui_flows::lock::Options::parse(&rest).map_err(AskUsage)?;
        derisk_gpui_flows::lock::run(options);
        return Ok(());
    }
    if args.peek().map(String::as_str) == Some("installer") {
        let backend: Vec<String> = args.skip(1).skip_while(|arg| arg != "--").skip(1).collect();
        return derisk_gpui_flows::installer::run(&backend)
            .map_err(|error| miette::miette!("{error}"));
    }
    if args.peek().map(String::as_str) == Some("setup") {
        let rest: Vec<String> = args.skip(1).collect();
        let dry_run = rest.iter().any(|arg| arg == "--dry-run");
        let keymap = rest
            .iter()
            .position(|arg| arg == "--keymap-socket")
            .and_then(|i| rest.get(i + 1))
            .map(std::path::PathBuf::from);
        derisk_gpui_flows::setup::run(dry_run, keymap.as_deref());
        return Ok(());
    }
    if args.peek().map(String::as_str) == Some("pick") {
        let pick = derisk_gpui::pick::Pick::from_args(args.skip(1)).map_err(AskUsage)?;
        // The portal reads the answer from stdout and whether there is one
        // from the exit status.
        match derisk_gpui::pick::pick(pick) {
            Some(answer) => {
                println!("{answer}");
                std::process::exit(0);
            }
            None => std::process::exit(1),
        }
    }
    if args.peek().map(String::as_str) == Some("choose") {
        let answer = derisk_gpui::choose(&mut std::io::stdin().lock());
        let answer = answer.map_err(|error| AskUsage(error.to_string()))?;
        let line = answer.and_then(|answer| answer.line().ok());
        if let Some(line) = &line {
            println!("{line}");
        }
        std::process::exit(i32::from(line.is_none()));
    }
    let (id, path) = match (args.next(), args.next(), args.next()) {
        (Some(id), path, None) if !id.starts_with('-') => (id, path.map(std::path::PathBuf::from)),
        _ => {
            return Err(Usage {
                apps: format!("apps: {}", derisk_gpui::Program::list()),
            }
            .into());
        }
    };
    // Accept the .desktop file name too, as `derisk launch` does.
    let id = id.strip_suffix(".desktop").unwrap_or(&id);
    derisk_gpui::run_with(id, path).map_err(|error| miette::miette!("{error}"))
}

/// Logs `tracing` events to stderr, which the session's unit or the
/// compositor that spawned this hands to the journal. `RUST_LOG` picks what
/// is logged: `info` and up when it is unset or does not parse.
fn logging() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .with_writer(std::io::stderr)
        // No colour escapes when stderr is the journal or a pipe.
        .with_ansi(std::io::stderr().is_terminal())
        .init();
}
