//! `derisk agent`: the agent protocol served by a headless shell, on stdio
//! or a socket.

use std::{
    io::{self, BufRead, BufReader, Write},
    os::unix::{
        fs::{DirBuilderExt, FileTypeExt, PermissionsExt},
        net::{UnixListener, UnixStream},
    },
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    thread,
};

use derisk_actions::systemd;
use derisk_geom::geom::rect;
use derisk_shell::shell::Shell;
use listenfd::ListenFd;
use tracing::{info, warn};

use super::{Result, usage::usage};

mod host;
use host::Host;

pub fn agent(args: &[String]) -> Result {
    let mut socket = None;
    let mut activated = false;
    let mut execute = false;
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--socket" => socket = Some(PathBuf::from(it.next().ok_or("--socket needs a path")?)),
            "--socket-activated" => activated = true,
            "--execute" => execute = true,
            other => return Err(usage(format!("unknown agent option: {other}"))),
        }
    }
    // Before any thread starts: taking systemd's socket also takes its
    // variables out of the environment.
    let listener = if activated {
        Some(passed()?)
    } else if let Some(path) = socket {
        Some(bind(&path)?)
    } else {
        None
    };
    let host = Arc::new(Mutex::new(Host {
        shell: Shell::new(rect(0, 0, 1920, 1080), false),
        execute,
        launches: 0,
        session_id: std::env::var("XDG_SESSION_ID").ok(),
    }));

    if let Some(interval) = systemd::watchdog_interval() {
        thread::spawn(move || {
            loop {
                systemd::notify_watchdog();
                thread::sleep(interval / 2);
            }
        });
    }

    let Some(listener) = listener else {
        systemd::notify_ready("serving the agent protocol on stdio");
        let mut stdout = io::stdout();
        for line in io::stdin().lock().lines() {
            let line = line?;
            if line.trim().is_empty() {
                continue;
            }
            let response = host.lock().map_err(|_| "shell poisoned")?.handle(&line);
            writeln!(stdout, "{response}")?;
            stdout.flush()?;
        }
        systemd::notify_stopping();
        return Ok(());
    };

    systemd::notify_ready("serving the agent protocol");
    info!("derisk agent socket ready");
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let host = Arc::clone(&host);
                thread::spawn(move || {
                    if let Err(e) = serve(stream, &host) {
                        info!("agent disconnected: {e}");
                    }
                });
            }
            Err(e) => warn!("accept failed: {e}"),
        }
    }
    systemd::notify_stopping();
    Ok(())
}

fn serve(stream: UnixStream, host: &Mutex<Host>) -> io::Result<()> {
    let mut writer = stream.try_clone()?;
    let mut reader = BufReader::new(stream);
    while let Some(line) = derisk_ipc::ipc::read_request(&mut reader)? {
        if line.trim().is_empty() {
            continue;
        }
        let response = host
            .lock()
            .map_err(|_| io::Error::other("shell poisoned"))?
            .handle(&line);
        writeln!(writer, "{response}")?;
    }
    Ok(())
}

/// The socket systemd passed. It arrives without close-on-exec, and every
/// systemctl, systemd-run and loginctl this process spawns would inherit
/// it, so listenfd sets the flag as it takes the socket.
fn passed() -> Result<UnixListener> {
    let missing = "no socket passed by systemd (LISTEN_PID/LISTEN_FDS)";
    // Checked here and not left to listenfd, which also takes a socket when
    // LISTEN_PID is missing.
    systemd::listen_fd().ok_or(missing)?;
    let listener = ListenFd::from_env().take_unix_listener(0)?;
    Ok(listener.ok_or(missing)?)
}

/// Binds a user-only socket, replacing a stale socket (never any other file).
fn bind(path: &Path) -> Result<UnixListener> {
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(dir)?;
        derisk_ipc::ipc::check_socket_dir(dir)?;
    }
    if let Ok(meta) = std::fs::symlink_metadata(path) {
        if !meta.file_type().is_socket() {
            return Err(format!("{} exists and is not a socket", path.display()).into());
        }
        // Never take over a socket something is still listening on.
        match UnixStream::connect(path) {
            Ok(_) => return Err(format!("{} is already in use", path.display()).into()),
            Err(e) if e.kind() == io::ErrorKind::ConnectionRefused => std::fs::remove_file(path)?,
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(e.into()),
        }
    }
    let listener = UnixListener::bind(path)?;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
    Ok(listener)
}
