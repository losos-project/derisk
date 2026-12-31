//! Other systems' files, the apps that open a file, and the links between
//! files of another system.

use std::{fs, os::unix::fs::symlink, path::Path};

use derisk_files::{Browser, FilesApp, OpenWith, OpeningApp, SystemFiles, fs_ops::Root};

#[test]
fn the_systems_are_listed_and_opened() {
    let systems = SystemFiles::listed(
        "windows\tWindows\t\nubuntu\tUbuntu\t/run/user/1000/losos-router/files/Ubuntu\nbroken\n",
    );
    let names: Vec<_> = systems.iter().map(SystemFiles::name).collect();
    assert_eq!(names, ["Windows", "Ubuntu"]);
    assert!(systems[1].holds(Path::new("/run/user/1000/losos-router/files/Ubuntu/home")));

    let folder = std::env::temp_dir().join(format!("derisk-files-systems-{}", std::process::id()));
    fs::create_dir_all(&folder).unwrap();
    let mut app = FilesApp::new(Browser::new("/"), Box::new(|_| Ok(())));
    app.systems = systems.clone();
    app.system_opened(&systems[0], Err("Windows did not start".into()));
    assert!(app.status().unwrap().starts_with("Could not open Windows"));
    app.system_opened(&systems[0], Ok(folder.clone()));
    assert_eq!(app.browser.as_ref().unwrap().cwd(), folder);
    assert!(app.systems[0].holds(&folder) && app.error().is_none());
    fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn an_app_is_chosen_once_or_always() {
    let listing = "text/markdown\norg.derisk.editor.desktop\tText Editor\torg.derisk.editor\t\n\
                   ubuntu.gedit.desktop\tgedit\tubuntu.gedit\tUbuntu\n";
    let mut open_with = OpenWith::listed(Path::new("/home/a/-notes.md"), listing);
    let labels: Vec<_> = open_with.apps.iter().map(OpeningApp::label).collect();
    assert_eq!(labels, ["Text Editor", "gedit (Ubuntu)"]);
    let gedit = open_with.apps[1].clone();
    let words = |open_with: &OpenWith| open_with.argv(&gedit).join(" ".as_ref());
    let once = "open --with ubuntu.gedit.desktop -- /home/a/-notes.md";
    assert_eq!(words(&open_with), once);
    open_with.always = true;
    let always = "open --with ubuntu.gedit.desktop --always -- /home/a/-notes.md";
    assert_eq!(words(&open_with), always);
}

#[test]
fn links_lead_nowhere_but_into_their_system() {
    let systems = std::env::temp_dir().join(format!("derisk-files-links-{}", std::process::id()));
    let ubuntu = systems.join("Ubuntu");
    fs::create_dir_all(ubuntu.join("usr/bin")).unwrap();
    fs::write(ubuntu.join("usr/bin/tool"), "").unwrap();
    symlink("usr/bin", ubuntu.join("bin")).unwrap();
    symlink("/usr/bin/tool", ubuntu.join("absolute")).unwrap();
    symlink("../../../../../etc/passwd", ubuntu.join("above")).unwrap();
    symlink("round", ubuntu.join("round")).unwrap();

    let root = Root::below(&systems, &ubuntu.join("bin")).unwrap();
    let follow = |path: &str| root.follow(&ubuntu.join(path));
    assert_eq!(follow("bin/tool"), Some(ubuntu.join("usr/bin/tool")));
    assert_eq!(follow("absolute"), Some(ubuntu.join("usr/bin/tool")));
    assert_eq!(follow("above"), Some(ubuntu.join("etc/passwd")));
    assert_eq!(follow("round"), None);
    assert_eq!(Root::below(&systems, Path::new("/usr")), None);
    assert_eq!(Root::below(&systems, &systems), None);
    fs::remove_dir_all(&systems).unwrap();
}
