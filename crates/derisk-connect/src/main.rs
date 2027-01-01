//! `derisk-connect`: the service behind Settings' Phones page (the library's
//! docs say how it works).

use std::{env, io::IsTerminal, path::PathBuf, sync::Arc, thread};

use derisk_connect::{
    Socket,
    service::{book::Book, bus::Bus, control::Control, desk::Desk, identity::Identity},
};
use derisk_words::Words;
use miette::{IntoDiagnostic, WrapErr, miette};
use tracing_subscriber::EnvFilter;

/// Where the service keeps what it has to know the next time.
struct Folders;

impl Folders {
    /// `$STATE_DIRECTORY`, which `StateDirectory=` sets, or `derisk-connect`
    /// under the XDG state folder.
    fn state() -> Option<PathBuf> {
        let set = env::var_os("STATE_DIRECTORY").filter(|folder| !folder.is_empty());
        set.map(PathBuf::from)
            .or_else(|| Some(dirs::state_dir()?.join("derisk-connect")))
    }

    /// Where a browser would put what it downloads.
    fn downloads() -> Option<PathBuf> {
        dirs::download_dir().or_else(|| Some(dirs::home_dir()?.join("Downloads")))
    }
}

fn main() -> miette::Result<()> {
    Words::speak_environment();
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        // No colour escapes when stderr is the journal or a pipe.
        .with_ansi(std::io::stderr().is_terminal())
        .init();

    let state = Folders::state().ok_or_else(|| miette!("no home folder"))?;
    let downloads = Folders::downloads().ok_or_else(|| miette!("no home folder"))?;
    let socket = Socket::path().ok_or_else(|| miette!("XDG_RUNTIME_DIR is unset"))?;
    std::fs::create_dir_all(&state).into_diagnostic()?;

    let bus = Bus::connect()
        .into_diagnostic()
        .wrap_err("asking the system's bus")?;
    let (name, laptop) = bus
        .computer()
        .into_diagnostic()
        .wrap_err("asking what this computer is called")?;
    let identity = Identity::of(&state, name, laptop)
        .into_diagnostic()
        .wrap_err_with(|| format!("reading {}", state.display()))?;
    let book = Book::of(&state)
        .into_diagnostic()
        .wrap_err_with(|| format!("reading {}", state.display()))?;
    let control = Control::at(&socket)
        .into_diagnostic()
        .wrap_err_with(|| format!("listening on {}", socket.display()))?;

    let desk = Arc::new(Desk::new(book, identity, Arc::new(bus), downloads));
    let answering = desk.clone();
    thread::spawn(move || control.serve(&answering));
    desk.look()
}
