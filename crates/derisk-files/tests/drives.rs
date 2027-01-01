//! The drives Files lists, opening one, and leaving one that was ejected.

use std::path::Path;

use derisk_files::{Browser, ClosedDrive, Drive, FilesApp};

const MOUNTS: &[u8] = b"/dev/vda2 / ext4 rw 0 0
sys-files /run/media/alice/MY\\040STICK fuse.losos-files rw,user_id=0 0 0
sys-shares /run/media/alice/Photos fuse.losos-files rw 0 0
/dev/sdb1 /run/media/alice/Card vfat rw 0 0
sys-files /run/media/bob/HIS fuse.losos-files rw 0 0
tmpfs /run/media/alice/Card/inner tmpfs rw 0 0
sys-files /run/media/alice/a\\134b fuse.losos-files rw 0 0
";

fn drives() -> Vec<Drive> {
    Drive::listed(MOUNTS, Path::new("/run/media/alice"))
}

fn eject(drive: &Drive) -> Option<String> {
    let argv = drive.eject_argv()?;
    Some(argv.map(|arg| arg.to_string_lossy().into_owned()).join("|"))
}

#[test]
fn lists_what_is_mounted_for_the_person() {
    let drives = drives();
    let names: Vec<&str> = drives.iter().map(|d| d.name.as_str()).collect();
    assert_eq!(names, ["Card", "MY STICK", "Photos", "a\\b"]);
    assert_eq!(drives[1].path, Path::new("/run/media/alice/MY STICK"));
    assert_eq!(Drive::listed(b"", Path::new("/run/media/alice")).len(), 0);
}

#[test]
fn network_shares_are_told_from_drives() {
    let shares = |drives: Vec<Drive>| -> Vec<String> {
        let shares = drives.into_iter().filter(Drive::is_share);
        shares.map(|share| share.name).collect()
    };
    assert_eq!(shares(drives()), ["Photos"]);
    let others = b"//nas/films /run/media/alice/Films cifs rw 0 0
nas:/music /run/media/alice/Music nfs4 rw 0 0
/dev/sdb1 /run/media/alice/Card vfat rw 0 0
";
    let others = Drive::listed(others, Path::new("/run/media/alice"));
    assert_eq!(shares(others), ["Films", "Music"]);
}

#[test]
fn each_is_ejected_by_the_machine_that_holds_it() {
    let drives = drives();
    assert_eq!(
        eject(&drives[1]).as_deref(),
        Some("losos-files|eject|MY STICK")
    );
    assert_eq!(
        eject(&drives[2]).as_deref(),
        Some("losos-shares|eject|Photos")
    );
    assert_eq!(eject(&drives[0]), None, "not LosOS's to eject");
    assert!(drives[0].eject().is_err());
}

#[test]
fn drives_of_a_folder_shared_from_the_computer_are_its_folders() {
    let media = std::env::temp_dir().join(format!("derisk-media-{}", std::process::id()));
    std::fs::create_dir_all(media.join("USB stick")).unwrap();
    let at = media.display();
    let own = "/dev/vda / ext4 rw 0 0\n".to_owned();
    let shared = format!("media {at} virtiofs rw 0 0\nmedia {at}/USB\\040stick virtiofs rw 0 0\n");
    let [own, shared] = [own, shared].map(|mounts| Drive::listed(mounts.as_bytes(), &media));
    std::fs::remove_dir_all(&media).unwrap();
    assert_eq!(own.len(), 0, "a folder that is left over is no drive");
    let [stick] = &shared[..] else {
        panic!("one drive, not {shared:?}");
    };
    assert_eq!(
        (stick.name.as_str(), stick.is_share()),
        ("USB stick", false)
    );
}

#[test]
fn an_ejected_drive_is_left_and_a_refusal_is_shown() {
    let media = std::env::temp_dir().join(format!("derisk-files-drives-{}", std::process::id()));
    let stick = media.join("STICK");
    std::fs::create_dir_all(stick.join("photos")).unwrap();
    let mounts = format!("sys-files {} fuse.losos-files rw 0 0\n", stick.display());
    let drives = Drive::listed(mounts.as_bytes(), &media);
    let mut app = FilesApp::new(Browser::new(stick.join("photos")), Box::new(|_| Ok(())));
    app.drives = drives.clone();

    app.ejected(&drives[0], Err("STICK is in use".into()));
    assert_eq!(app.drives, drives);
    assert!(app.status().unwrap().starts_with("Could not eject STICK"));
    assert!(app.error().unwrap().details().contains("STICK is in use"));

    app.ejected(&drives[0], Ok(()));
    assert_eq!(app.drives.len(), 0);
    assert_eq!(app.status(), Some("You can unplug STICK now"));
    let cwd = app.browser.as_ref().unwrap().cwd().to_owned();
    assert!(!cwd.starts_with(&stick), "{cwd:?}");
    std::fs::remove_dir_all(&media).unwrap();
}

#[test]
fn the_computers_own_drives_are_listed_and_opened() {
    let closed = ClosedDrive::listed(
        "sdb1\tWindows\tntfs\t500000000000\nsdc\t2 TB drive\text4\t2000000000000\nsdd\n",
    );
    let names: Vec<&str> = closed.iter().map(ClosedDrive::name).collect();
    assert_eq!(names, ["Windows", "2 TB drive"]);

    let folder = std::env::temp_dir().join(format!("derisk-files-closed-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let mut app = FilesApp::new(Browser::new("/"), Box::new(|_| Ok(())));
    app.closed = closed.clone();

    app.opened(&closed[0], Err("Not allowed".into()));
    assert_eq!(app.closed, closed);
    assert!(app.status().unwrap().starts_with("Could not open Windows"));
    assert!(app.error().unwrap().details().contains("Not allowed"));

    app.opened(&closed[0], Ok(folder.clone()));
    assert_eq!(app.closed, closed[1..]);
    assert_eq!(app.browser.as_ref().unwrap().cwd(), folder);
    assert!(app.error().is_none());
    std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn an_encrypted_drive_asks_for_its_password_until_it_is_right() {
    let closed = ClosedDrive::listed(
        "sda1\tData\tntfs\t9\nsdb1\t1 TB drive\tBitLocker\t9\nstick-sda1\t16 GB drive\tcrypto_LUKS\t9\n",
    );
    let encrypted: Vec<bool> = closed.iter().map(ClosedDrive::is_encrypted).collect();
    assert_eq!(encrypted, [false, true, true]);

    let mut app = FilesApp::new(Browser::new("/"), Box::new(|_| Ok(())));
    app.ask_password(&closed[1]);
    assert_eq!(app.take_password(), None, "nothing was typed");
    let prompt = app.prompt.as_mut().unwrap();
    assert!(prompt.kind.is_secret());
    prompt.text = "secret".to_owned();
    assert!(!format!("{prompt:?}").contains("secret"));
    let given = app.take_password();
    assert_eq!(given, Some((closed[1].clone(), "secret".to_owned())));
    assert!(app.prompt.is_none());

    app.opened(&closed[1], Err("The password is wrong".into()));
    assert!(app.error().unwrap().details().contains("password is wrong"));
    assert_eq!(app.prompt.as_ref().unwrap().text, "");
    app.opened(&closed[0], Err("Not allowed".into()));
    app.prompt = None;
    app.run_action(Some("folder"));
    assert_eq!(app.take_password(), None, "a name is no password");
    assert!(app.prompt.is_some());
}
