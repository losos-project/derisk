//! `xdg-desktop-portal-derisk`: serves the portal backend on the session
//! bus until the bus goes away. D-Bus activates it the first time
//! xdg-desktop-portal asks for `org.freedesktop.impl.portal.desktop.derisk`.

use derisk_words::Words;
use std::{
    io::IsTerminal,
    sync::{Arc, RwLock},
};

use ashpd::{backend::Builder, zbus};
use derisk_decode::Decoder;
use derisk_portal::{
    BUS_NAME,
    agent::Session,
    dialogs::Dialogs,
    inhibit::Inhibit,
    portal::{self, Background, FileChooser, Questions, Screenshots, Settings, Wallpaper},
    prompter::Prompter,
};
use futures_task::{FutureObj, Spawn, SpawnError};
use miette::{IntoDiagnostic, WrapErr};
use tracing_subscriber::EnvFilter;

/// Has the portal's tasks run on this process's runtime.
struct OnTokio;

impl Spawn for OnTokio {
    fn spawn_obj(&self, task: FutureObj<'static, ()>) -> Result<(), SpawnError> {
        tokio::spawn(task);
        Ok(())
    }
}

impl OnTokio {
    /// Serves the portals until the bus goes away.
    #[tokio::main(flavor = "current_thread")]
    async fn serve() -> miette::Result<()> {
        Words::speak_environment();
        let connection = zbus::connection::Builder::session()
            .build()
            .await
            .into_diagnostic()
            .wrap_err("connecting to the session bus")?;
        let appearance = Arc::new(RwLock::new(None));
        tokio::spawn(portal::watch_theme(
            connection.clone(),
            Arc::clone(&appearance),
        ));
        let runtime = tokio::runtime::Handle::current();
        let session = Session::find();
        Background::new(session.clone(), runtime.clone())
            .serve(&connection)
            .await
            .into_diagnostic()
            .wrap_err("serving the Background portal")?;
        // Without a system bus the screen can still be kept on.
        let system = zbus::Connection::system()
            .await
            .inspect_err(|e| tracing::warn!("no logind: {e}"))
            .ok();
        Inhibit::new(connection.clone(), system)
            .serve()
            .await
            .into_diagnostic()
            .wrap_err("serving the Inhibit portal")?;
        let dialogs = Dialogs::new(runtime).in_session(session);
        Questions::serve(&connection, &dialogs)
            .await
            .into_diagnostic()
            .wrap_err("serving the portals that ask the person")?;
        // The portals do not need it, and gcr's own may have been faster.
        if let Err(error) = Prompter::serve(&connection, &dialogs).await {
            tracing::warn!("passwords are asked for elsewhere: {error}");
        }
        Builder::new(BUS_NAME)
            .into_diagnostic()
            .wrap_err_with(|| format!("serving {BUS_NAME}"))?
            .with_spawn(OnTokio)
            .settings(Settings { appearance })
            .file_chooser(FileChooser::new(dialogs.clone()))
            .screenshot(Screenshots::new(dialogs.clone()))
            .wallpaper(Wallpaper::new(dialogs))
            // Serves until the bus connection closes.
            .build_with_connection(connection)
            .await
            .into_diagnostic()
            .wrap_err_with(|| format!("serving {BUS_NAME}"))?;
        Ok(())
    }

    /// Logs `tracing` events to stderr, which D-Bus activation hands to the
    /// journal. `RUST_LOG` picks what is logged: `info` and up when it is unset
    /// or does not parse.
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
}

fn main() -> miette::Result<()> {
    if std::env::args().nth(1).as_deref() == Some(Decoder::word()) {
        return Decoder::serve().into_diagnostic();
    }
    OnTokio::logging();
    OnTokio::serve()
}
