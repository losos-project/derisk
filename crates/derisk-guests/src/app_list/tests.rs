use super::*;

fn list(guest: Guest, folder: &str) -> AppList {
    let data = std::env::temp_dir().join(format!("{folder}-{}", std::process::id()));
    AppList {
        guest,
        data,
        read: None,
    }
}

#[test]
fn lists_installed_apps_before_the_pixels_own() {
    let list = list(Guest::Android, "derisk-guests-pixel");
    let folder = list.data.join("android-app-support");
    fs::create_dir_all(&folder).unwrap();
    fs::write(
        folder.join("apps.tsv"),
        "com.android.chrome\tChrome\tsystem\n\
         org.fdroid.fdroid\tF-Droid\tuser\n\
         com.android.settings\tSettings\tsystem\n\
         broken line\n\
         com.example\t\tuser\n",
    )
    .unwrap();
    let apps = list.apps();
    let names: Vec<&str> = apps.iter().map(|a| a.name.as_str()).collect();
    assert_eq!(names, ["com.example", "F-Droid", "Chrome", "Settings"]);
    assert_eq!(apps[1].icon, folder.join("icons/org.fdroid.fdroid.png"));
    assert!(!apps[1].system && apps[2].system && list.written().is_some());
    fs::remove_dir_all(&list.data).unwrap();
}

#[test]
fn reads_windows_from_its_desktop_entries() {
    let list = list(Guest::Windows, "derisk-guests-windows");
    let folder = list.data.join("applications");
    fs::create_dir_all(&folder).unwrap();
    for (file, name) in [
        ("windows.notepad", "Notepad"),
        ("windows.calc", "Calculator"),
        ("macos.com.apple.TextEdit", "TextEdit"),
        ("puredarwin.org.puredarwin.Calculator", "Calculator"),
        ("org.derisk.windows", "Windows"),
    ] {
        let entry = format!("[Desktop Entry]\nType=Application\nName={name}\n");
        fs::write(folder.join(format!("{file}.desktop")), entry).unwrap();
    }
    let apps = list.apps();
    let ids: Vec<&str> = apps.iter().map(|a| a.id.as_str()).collect();
    assert_eq!(ids, ["calc", "notepad"]);
    assert!(apps[1].icon.ends_with("128x128/apps/windows.notepad.png"));
    fs::remove_dir_all(&list.data).unwrap();
}

#[test]
fn reads_each_linux_system_by_itself() {
    let list = list(Guest::Ubuntu, "derisk-guests-linux");
    let folder = list.data.join("applications");
    fs::create_dir_all(&folder).unwrap();
    for (file, name) in [
        ("ubuntu.foot", "Ubuntu Terminal"),
        ("fedora.foot", "Fedora Terminal"),
    ] {
        let entry = format!("[Desktop Entry]\nType=Application\nName={name}\n");
        fs::write(folder.join(format!("{file}.desktop")), entry).unwrap();
    }
    let ubuntu = list.apps();
    let fedora = AppList {
        guest: Guest::Fedora,
        ..list.clone()
    }
    .apps();
    assert_eq!(
        (ubuntu.len(), ubuntu[0].name.as_str()),
        (1, "Ubuntu Terminal")
    );
    assert_eq!(
        (fedora.len(), fedora[0].name.as_str()),
        (1, "Fedora Terminal")
    );
    fs::remove_dir_all(&list.data).unwrap();
}

#[test]
fn follows_the_system_that_runs_in_macoss_place() {
    let mut list = list(Guest::MacOs, "derisk-guests-in-place");
    let folder = list.data.join("applications");
    fs::create_dir_all(&folder).unwrap();
    let entry = folder.join("puredarwin.org.puredarwin.Calculator.desktop");
    fs::write(entry, "[Desktop Entry]\nName=Calculator\n").unwrap();
    assert_eq!(list.news(Guest::MacOs), Some(vec![]));
    assert_eq!(list.news(Guest::MacOs), None);
    let apps = list.news(Guest::PureDarwin).unwrap();
    assert_eq!(apps[0].id, "org.puredarwin.Calculator");
    assert_eq!(list.news(Guest::PureDarwin), None);
    fs::remove_dir_all(&list.data).unwrap();
}
