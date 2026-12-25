//! The palette's entries and how a query finds them.

mod assistant;
mod commands;
mod files;
mod search;
mod web;
mod windows;

use derisk_actions::{
    action::Action,
    keys::{self, Key, Mods},
};
use derisk_geom::geom::rect;
use derisk_shell::{
    palette::{self, Entry},
    shell::Shell,
};

fn shell() -> Shell {
    Shell::new(rect(0, 0, 1920, 1080), false)
}

fn apps() -> Vec<palette::App> {
    vec![
        palette::app(
            "org.derisk.files",
            "Files",
            "Browse files",
            "🗀",
            &["folders"],
        ),
        palette::app(
            "org.derisk.editor",
            "Text Editor",
            "Edit plain-text files",
            "📝",
            &["notepad"],
        ),
    ]
}

fn titles(entries: &[Entry], hits: &[usize]) -> Vec<String> {
    hits.iter().map(|&i| entries[i].title.clone()).collect()
}

#[test]
fn super_space_toggles_the_palette() {
    let super_ = Mods {
        logo: true,
        ..Mods::default()
    };
    assert_eq!(
        keys::binding(super_, Key::Space),
        Some(Action::Palette { visible: None })
    );
    let mut shell = shell();
    assert!(!shell.palette_visible());
    shell.apply(Action::Palette { visible: None }).unwrap();
    assert!(shell.palette_visible());
    shell
        .apply(Action::Palette {
            visible: Some(false),
        })
        .unwrap();
    assert!(!shell.palette_visible());
}

/// Opens workspaces 2 and 3 (each holding one window); workspaces are
/// dynamic, so empty ones do not exist.
fn open_three_workspaces(shell: &mut Shell) {
    for n in [2, 3] {
        let (w, _) = shell.map_window("foot", "sh");
        shell
            .apply(Action::MoveToWorkspace {
                window: Some(w.get()),
                workspace: n,
            })
            .unwrap();
    }
}
