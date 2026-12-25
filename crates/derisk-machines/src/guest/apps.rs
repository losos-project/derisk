//! The apps a guest has, as `losos-guest-run --list` and a template's
//! `.apps` file write them.

use std::{fmt::Write, path::PathBuf};

use crate::setup::TEMPLATE_DIR;

/// An app a guest can open.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GuestApp {
    /// Its desktop file ID, without `.desktop`.
    pub id: String,
    /// Its name.
    pub name: String,
}

/// The apps in `losos-guest-run --list`'s output. A line without a tab, or
/// with an empty ID or a path for one, is not an app.
pub fn parse_apps(list: &str) -> impl Iterator<Item = GuestApp> + '_ {
    list.lines().filter_map(|line| {
        let (id, name) = line.split_once('\t')?;
        let id = id.trim().trim_end_matches(".desktop");
        let name = name.trim();
        (!id.is_empty() && !id.contains('/')).then(|| GuestApp {
            id: id.to_owned(),
            name: if name.is_empty() { id } else { name }.to_owned(),
        })
    })
}

/// The apps a template's guest has when it is new, in the file the OS ships
/// beside the template's image: `<template>.apps` under
/// [`TEMPLATE_DIR`] in the first of `data_dirs` that has one, in
/// `losos-guest-run --list`'s format. It is how a machine that has never
/// run offers its apps before its guest could be asked, and how a machine
/// made to hold one kind of app (Flatpak's, say) is found by what it holds.
/// `None` when no template of that name ships a list.
#[must_use]
pub fn template_apps(data_dirs: &[PathBuf], template: &str) -> Option<Vec<GuestApp>> {
    // A name pm accepts cannot climb out of the directory, but this one
    // came from a domain definition anyone with libvirt's ear could write.
    if template.is_empty() || template.contains('/') || template.starts_with('.') {
        return None;
    }
    data_dirs.iter().find_map(|dir| {
        let list =
            derisk_sys::fs::read_to_string(dir.join(TEMPLATE_DIR).join(format!("{template}.apps")))
                .ok()?;
        Some(parse_apps(&list).collect())
    })
}

/// `apps` in `losos-guest-run --list`'s format, which [`parse_apps`] reads
/// back: how the desktop keeps a machine's apps while it is off.
#[must_use]
pub fn list_apps(apps: &[GuestApp]) -> String {
    let mut list = String::new();
    for app in apps {
        // Writing to a String cannot fail.
        let _ = writeln!(list, "{}\t{}", app.id, app.name);
    }
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_template_ships_its_apps_beside_its_image() {
        let root = std::env::temp_dir().join(format!(
            "derisk-machines-template-apps-{}",
            derisk_sys::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        let (a, b) = (root.join("a"), root.join("b"));
        std::fs::create_dir_all(b.join(TEMPLATE_DIR)).unwrap();
        std::fs::write(
            b.join(TEMPLATE_DIR).join("losos-flatpak.apps"),
            "io.github.kolunmi.Bazaar\tBazaar\n",
        )
        .unwrap();
        let dirs = [a, b];
        assert_eq!(
            template_apps(&dirs, "losos-flatpak").unwrap(),
            [GuestApp {
                id: "io.github.kolunmi.Bazaar".into(),
                name: "Bazaar".into()
            }]
        );
        assert_eq!(template_apps(&dirs, "losos-guest"), None);
        assert_eq!(
            template_apps(&dirs, "../b/losos/machines/losos-flatpak"),
            None
        );
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_list_reads_back_as_it_was() {
        let apps = vec![
            GuestApp {
                id: "org.gnome.Maps".into(),
                name: "Maps".into(),
            },
            GuestApp {
                id: "foot".into(),
                name: "Foot".into(),
            },
        ];
        assert_eq!(parse_apps(&list_apps(&apps)).collect::<Vec<_>>(), apps);
    }

    #[test]
    fn lists_apps() {
        let list = "org.derisk.files\tFiles\nfoot.desktop\tTerminal\n\
                    \nnot an app\nbare\t\n\tNameless\n/etc/x.png\tPath\n";
        let apps: Vec<_> = parse_apps(list).collect();
        assert_eq!(
            apps,
            [
                GuestApp {
                    id: "org.derisk.files".into(),
                    name: "Files".into()
                },
                GuestApp {
                    id: "foot".into(),
                    name: "Terminal".into()
                },
                GuestApp {
                    id: "bare".into(),
                    name: "bare".into()
                },
            ]
        );
    }
}
