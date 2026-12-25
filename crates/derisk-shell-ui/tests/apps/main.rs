//! What a window is called and looks like, from its app ID.

mod icons;

use derisk_desktop::{apps::Apps, desktop::DesktopEntry};

fn entry(id: &str, body: &str) -> DesktopEntry {
    let text = format!("[Desktop Entry]\nType=Application\n{body}");
    DesktopEntry::parse(id, &text).unwrap()
}

#[test]
fn names_and_icons_come_from_the_matching_desktop_file() {
    let firefox = entry(
        "org.mozilla.firefox.desktop",
        "Name=Firefox\nIcon=firefox\nExec=firefox %u\n",
    );
    let code = entry(
        "code.desktop",
        "Name=Visual Studio Code\nIcon=vscode\nStartupWMClass=Code\nExec=/usr/bin/code %F\n",
    );
    let files = entry(
        "org.derisk.files.desktop",
        "Name=Files\nIcon=system-file-manager\nExec=derisk launch org.derisk.files\n",
    );
    let editor = entry(
        "org.derisk.editor.desktop",
        "Name=Text Editor\nExec=derisk launch org.derisk.editor\n",
    );
    let apps = Apps::new([(&files, "📁"), (&editor, "📝"), (&firefox, ""), (&code, "")]);

    // The desktop file ID, case-insensitively.
    let look = apps.look("org.mozilla.Firefox");
    assert_eq!((look.name.as_ref(), look.icon), ("Firefox", "firefox"));
    // StartupWMClass.
    assert_eq!(apps.look("Code").name, "Visual Studio Code");
    // The last part of a reverse-DNS ID, either way round.
    assert_eq!(apps.look("firefox").name, "Firefox");
    // The program, when it is the app's own.
    assert_eq!(apps.look("code").name, "Visual Studio Code");
    // Core apps keep their glyph; without an Icon key the app ID is tried.
    let look = apps.look("org.derisk.editor");
    assert_eq!(
        (look.name.as_ref(), look.icon, look.glyph),
        ("Text Editor", "org.derisk.editor", "📝")
    );
    // The palette's desktop file IDs, with their `.desktop`.
    let look = apps.look("org.derisk.files.desktop");
    assert_eq!(
        (look.name.as_ref(), look.icon),
        ("Files", "system-file-manager")
    );
    assert_eq!(
        apps.look("org.derisk.editor.desktop").icon,
        "org.derisk.editor"
    );
    // `derisk` starts every core app, so it names none of them.
    assert_eq!(apps.look("derisk").name, "Derisk");
}

#[test]
fn unknown_app_ids_still_read_as_names() {
    let apps = Apps::default();
    let look = apps.look("org.example.notes");
    assert_eq!(
        (look.name.as_ref(), look.icon, look.glyph),
        ("Notes", "org.example.notes", "")
    );
    assert_eq!(apps.look("foot").name, "Foot");
    assert_eq!(apps.look("").name, "");
}

#[test]
fn games_and_heavy_editors_turn_focus_mode_on_and_players_do_not() {
    let blender = entry(
        "blender.desktop",
        "Name=Blender\nExec=blender %f\nCategories=Graphics;3DGraphics;\n",
    );
    let lmms = entry(
        "lmms.desktop",
        "Name=LMMS\nExec=lmms %f\nCategories=Qt;AudioVideo;Audio;Midi;Sequencer;\n",
    );
    let vlc = entry(
        "vlc.desktop",
        "Name=VLC\nExec=vlc %U\nCategories=AudioVideo;Player;Recorder;\n",
    );
    assert!(blender.wants_focus() && lmms.wants_focus());
    assert!(!vlc.wants_focus());
    let apps = Apps::new([(&blender, ""), (&vlc, "")]);
    assert!(apps.look("blender").focus);
    assert!(!apps.look("vlc").focus);
    // A window no desktop file describes never turns it on.
    assert!(!apps.look("org.example.game").focus);
}
