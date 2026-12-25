//! The order thread: installs, updates and removals, one at a time.

use crossbeam_channel::{Receiver, Sender};

use super::{
    super::{Event, Order},
    Found,
    catalogue::{load, refresh},
};
use crate::{
    appstream::Language,
    flatpak::{self, Flatpak, REMOTE},
};

pub(super) fn order_loop(
    flatpak: &dyn Flatpak,
    orders: &Receiver<Order>,
    events: &Sender<Event>,
    found: &Found,
) {
    let language = Language::from_env();
    if load(flatpak, events, &language, found, true).is_err() || events.send(Event::Idle).is_err() {
        return;
    }
    while let Ok(order) = orders.recv() {
        // Only a refresh changes the catalogue; anything else changes
        // what is installed, and an open changes nothing.
        let (done, reread) = match order {
            Order::Refresh => (
                refresh(flatpak, events).map(|()| "Flathub's catalogue is up to date".into()),
                Some(true),
            ),
            Order::Install { id, name } => (install(flatpak, events, &id, &name), Some(false)),
            Order::Remove {
                id,
                name,
                installation,
            } => {
                let _ = events.send(Event::Doing(format!("Removing {name}")));
                let flag = format!("--{installation}");
                let args = ["uninstall", &flag, "--noninteractive", "-y", &id];
                (
                    run(flatpak, events, &args).map(|_| format!("Removed {name}")),
                    Some(false),
                )
            }
            Order::Update(app) => {
                let _ = events.send(Event::Doing(match &app {
                    Some((_, name)) => format!("Updating {name}"),
                    None => "Updating every app".into(),
                }));
                let mut args = vec!["update", "--noninteractive", "-y"];
                args.extend(app.as_ref().map(|(id, _)| id.as_str()));
                let done = run(flatpak, events, &args).map(|_| match &app {
                    Some((_, name)) => format!("Updated {name}"),
                    None => "Every app is up to date".into(),
                });
                (done, Some(false))
            }
            Order::Open(id) => (flatpak.open(&id).map(|()| String::new()), None),
            Order::File(path) => (from_file(flatpak, events, &path), Some(true)),
        };
        // Read again before saying it is done, so the page never shows
        // the old state with the buttons back on.
        if let Some(catalogue) = reread
            && load(flatpak, events, &language, found, catalogue).is_err()
        {
            return;
        }
        if events.send(Event::Done(done)).is_err() {
            return;
        }
    }
}

/// Runs flatpak, passing its lines on as events.
pub(super) fn run(
    flatpak: &dyn Flatpak,
    events: &Sender<Event>,
    args: &[&str],
) -> Result<String, String> {
    flatpak.run(args, &mut |line| {
        let _ = events.try_send(Event::Line {
            line: line.to_owned(),
            progress: flatpak::progress(line),
        });
    })
}

/// Installs `id` for the whole system, which the OS lets its
/// administrators do without a password; failing that on this computer,
/// for this person alone, from the app's own flatpakref, which needs no
/// remote set up.
fn install(
    flatpak: &dyn Flatpak,
    events: &Sender<Event>,
    id: &str,
    name: &str,
) -> Result<String, String> {
    let _ = events.send(Event::Doing(format!("Installing {name}")));
    let system = run(
        flatpak,
        events,
        &["install", "--system", "--noninteractive", "-y", REMOTE, id],
    );
    match system {
        Ok(_) => Ok(format!("Installed {name}")),
        Err(_) => {
            let flatpakref = format!("https://dl.flathub.org/repo/appstream/{id}.flatpakref");
            run(
                flatpak,
                events,
                &["install", "--user", "--noninteractive", "-y", &flatpakref],
            )
            .map(|_| format!("Installed {name} for you"))
        }
    }
}

/// Installs from a `.flatpakref` or adds a `.flatpakrepo`'s remote,
/// for this person alone, from a copy under a name flatpak takes.
fn from_file(
    flatpak: &dyn Flatpak,
    events: &Sender<Event>,
    path: &std::path::Path,
) -> Result<String, String> {
    let contents = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let file = flatpak::RefFile::parse(&name, &contents)
        .ok_or_else(|| format!("{name} is not a .flatpakref or .flatpakrepo file"))?;
    let _ = events.send(Event::Doing(if file.repo {
        format!("Adding {}", file.title)
    } else {
        format!("Installing {}", file.title)
    }));
    let there = flatpak.put(&file.name, &contents)?;
    if file.repo {
        let args = [
            "remote-add",
            "--user",
            "--if-not-exists",
            "--from",
            file.remote(),
            &there,
        ];
        run(flatpak, events, &args).map(|_| format!("Added {}", file.title))
    } else {
        let args = [
            "install",
            "--user",
            "--noninteractive",
            "-y",
            "--from",
            &there,
        ];
        run(flatpak, events, &args).map(|_| format!("Installed {}", file.title))
    }
}
