//! With a script in flatpak's place.

use std::{fs, path::PathBuf, process::Command};

use super::*;

/// A folder with a `flatpak` in it, which lets nobody install for everyone.
struct Folder(PathBuf);

impl Folder {
    const FLATPAK: &str = r#"#!/bin/sh
echo "$*" >> "$(dirname "$0")/asked"
case "$*" in
"remotes "*) printf 'near\tNear by\thttps://near.example\tsystem\n'
             printf 'away\tFar away\thttps://away.example\tsystem\n' ;;
--installations) echo /nowhere ;;
--print-updated-env) echo XDG_DATA_DIRS=/usr/share ;;
--default-arch) echo x86_64 ;;
"remote-ls "*near) printf 'org.mozilla.firefox\tnear\norg.example.App\tnear\n' ;;
"install --system "*) echo 'Warning: slow' >&2
                      echo 'error: Deploy not allowed for user' >&2; exit 1 ;;
"install --user "*broken) echo 'error: No room' >&2; exit 1 ;;
"remote-add "* | "install --user "*) ;;
*) echo 'error: Out of reach' >&2; exit 1 ;;
esac
"#;

    fn new(name: &str) -> Self {
        let folder = std::env::temp_dir().join(format!("derisk-{name}-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        // A program still open for writing can't be run, and another test
        // that starts a process hands it our open files for a moment. So
        // only `install` ever opens this one for writing.
        fs::write(folder.join("source"), Self::FLATPAK).unwrap();
        let (from, to) = (folder.join("source"), folder.join("flatpak"));
        let mut copy = Command::new("install");
        assert!(
            copy.args(["-m", "755"])
                .args([from, to])
                .status()
                .unwrap()
                .success()
        );
        Self(folder)
    }

    fn flatpak(&self) -> Flatpak {
        Flatpak(self.0.join("flatpak").into())
    }

    /// Its last `count` calls.
    fn asked(&self, count: usize) -> Vec<String> {
        let asked = fs::read_to_string(self.0.join("asked")).unwrap();
        let asked: Vec<_> = asked.lines().map(str::to_owned).collect();
        asked[asked.len() - count..].to_vec()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        drop(fs::remove_dir_all(&self.0));
    }
}

#[test]
fn a_remote_out_of_reach_hides_only_its_own_browsers() {
    let folder = Folder::new("choice-offers");
    let browsers = folder.flatpak().browsers();
    assert_eq!(browsers.len(), 1);
    assert_eq!(browsers[0].id, "org.mozilla.firefox.desktop");
    assert_eq!(browsers[0].remote.as_ref().unwrap().title, "Near by");
}

#[test]
fn who_may_not_install_for_everyone_installs_for_themselves() {
    let folder = Folder::new("choice-installs");
    let flatpak = folder.flatpak();
    let remote = flatpak.setup().unwrap().remotes()[0].clone();
    assert_eq!(flatpak.install(&remote, "org.example.App"), Ok(()));
    assert_eq!(
        folder.asked(2),
        [
            "remote-add --user --title=Near by near https://near.example",
            "install --user --noninteractive -y near org.example.App",
        ]
    );
    assert_eq!(
        flatpak.install(&remote, "org.example.broken"),
        Err("No room".into())
    );
}

#[test]
fn without_flatpak_nothing_is_offered() {
    let flatpak = Flatpak("/nowhere/flatpak".into());
    assert_eq!(flatpak.browsers(), []);
    assert!(
        flatpak
            .setup()
            .unwrap_err()
            .starts_with("cannot run flatpak")
    );
}
