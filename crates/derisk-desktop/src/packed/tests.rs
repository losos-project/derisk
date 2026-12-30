use std::os::unix::process::ExitStatusExt;

use super::*;

fn words(words: &str) -> Vec<String> {
    words.split(' ').map(str::to_owned).collect()
}

#[test]
fn only_derisks_own_installed_apps_are_found() {
    let dir = env::temp_dir().join(format!("derisk-packed-{}", std::process::id()));
    for id in [
        "org.derisk.files",
        "org.derisk.macos-arm64",
        "org.gimp.GIMP",
    ] {
        fs::create_dir_all(dir.join("app").join(id).join("current/active/files")).unwrap();
    }
    let find = |id| Packed::find_in(&dir, id, Path::new("/nowhere"));
    assert!(find("org.derisk.files").is_some());
    assert!(find("org.derisk.macos-arm64").is_some());
    for id in [
        "org.derisk.viewer",
        "org.gimp.GIMP",
        "org.derisk.",
        "org.derisk.../files",
    ] {
        assert_eq!(find(id), None, "{id}");
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_flatpak_older_than_the_image_is_left() {
    let dir = env::temp_dir().join(format!("derisk-built-{}", std::process::id()));
    let app = dir.join("app/org.derisk.files/current/active/files");
    let build = |prefix: &Path, time: &str| {
        fs::create_dir_all(prefix.join("share/derisk")).unwrap();
        fs::write(prefix.join("share/derisk/built"), time).unwrap();
    };
    let found = || Packed::find_in(&dir, "org.derisk.files", &dir).is_some();
    build(&app, "1798646553\n");
    assert!(found(), "the image does not say");
    for (image, flatpak) in [
        ("1798646553", true),
        ("1798646552", true),
        ("1798646554", false),
    ] {
        build(&dir, image);
        assert_eq!(found(), flatpak, "{image}");
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_image_opens_what_a_flatpak_cannot_see() {
    for hidden in ["/tmp/shot.png", "/etc/hosts", "/usr", "/run/user/1000/a"] {
        assert!(Packed::is_hidden(hidden), "{hidden}");
    }
    for seen in [
        "/",
        "/home/me/tmp",
        "/run/media/me/STICK",
        "/mnt/a",
        "etc",
        "-e",
    ] {
        assert!(!Packed::is_hidden(seen), "{seen}");
    }
    assert_eq!(Packed::find("org.derisk.monitor", &[]), None);
}

#[test]
fn the_command_names_both_programs() {
    let packed = Packed {
        id: "org.derisk.files".to_owned(),
    };
    let program = words("/bin/derisk-gpui org.derisk.files");
    assert_eq!(
        packed.command(Path::new("/bin/derisk"), &program, &words("/home/me")),
        words("/bin/derisk app org.derisk.files /bin/derisk-gpui org.derisk.files -- /home/me")
    );
}

#[test]
fn the_image_takes_over_only_from_one_that_never_opened() {
    let (soon, late) = (Duration::from_millis(300), Duration::from_mins(1));
    let failed = ExitStatus::from_raw(1 << 8);
    assert!(Packed::is_broken(failed, soon));
    assert!(!Packed::is_broken(failed, late));
    assert!(!Packed::is_broken(ExitStatus::from_raw(0), soon));
    assert!(!Packed::is_broken(ExitStatus::from_raw(15), soon));
}
