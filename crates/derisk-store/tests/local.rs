//! Running the flatpak program: `tests/data/flatpak` in its place.

#![cfg(target_os = "linux")]

use std::{
    path::Path,
    sync::mpsc::{Receiver, channel},
    time::{Duration, Instant},
};

use derisk_store::flatpak::{Flatpak, Local};

/// flatpak as the store runs it, but the stand-in.
fn local() -> Local {
    Local::at(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/flatpak"))
}

/// Opens `id`, and returns where a failure to open it arrives.
fn open(id: &str) -> Receiver<String> {
    let (tell, told) = channel();
    let failed = Box::new(move |why| tell.send(why).unwrap());
    local().open(id, failed).unwrap();
    told
}

/// The processes this one started that ended and nobody waited for.
fn zombies() -> usize {
    let me = std::process::id().to_string();
    std::fs::read_dir("/proc")
        .unwrap()
        .filter_map(|entry| std::fs::read_to_string(entry.ok()?.path().join("stat")).ok())
        .filter(|stat| {
            // After the name in brackets: the state, then the parent.
            let mut after = stat.rsplit(')').next().unwrap_or_default().split(' ');
            after.nth(1) == Some("Z") && after.next() == Some(&me)
        })
        .count()
}

#[test]
fn an_app_that_does_not_open_says_why() {
    let soon = Duration::from_secs(5);
    let why = open("org.example.Missing").recv_timeout(soon).unwrap();
    assert_eq!(why, "app/org.example.Missing/x86_64/master not installed");
    let why = open("org.example.Silent").recv_timeout(soon).unwrap();
    assert_eq!(why, "it ended at once, with exit status: 3");
}

#[test]
fn an_app_that_opens_is_not_waited_for_and_leaves_no_zombie() {
    let started = Instant::now();
    let long = open("org.example.Long");
    assert!(started.elapsed() < Duration::from_secs(2));
    // Ending well is no failure, and drops its end of the channel.
    assert!(open("org.example.Quick").recv().is_err());
    let deadline = Instant::now() + Duration::from_secs(5);
    while zombies() > 0 {
        assert!(Instant::now() < deadline, "a zombie stays");
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(long.try_recv().is_err());
}

#[test]
fn flatpak_says_its_own_words_untranslated() {
    assert_eq!(
        local().run(&["say", "language"], &mut |_| {}),
        Ok("C\n".into())
    );
}
