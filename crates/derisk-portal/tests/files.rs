//! The files the portals hand out and take in, in a folder of their own.

use std::{
    fs,
    path::{Path, PathBuf},
};

use derisk_portal::files::{
    image_extension, install_wallpaper, keep_screenshot, path_from_uri, pictures_dir,
    uri_from_path, utc_timestamp,
};

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("derisk-portal-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn round_trips_uris() {
    let path = Path::new("/home/a b/Pictures/ü%.png");
    let uri = uri_from_path(path);
    assert_eq!(uri, "file:///home/a%20b/Pictures/%C3%BC%25.png");
    assert_eq!(path_from_uri(&uri).unwrap(), path);
    assert_eq!(
        path_from_uri("file://localhost/tmp/x").unwrap(),
        Path::new("/tmp/x")
    );
}

#[test]
fn refuses_uris_that_are_not_local_files() {
    assert_eq!(path_from_uri("https://example.com/x.png"), None);
    assert_eq!(path_from_uri("file://host/x.png"), None);
    assert_eq!(path_from_uri("file:///a/%00b"), None);
    assert_eq!(path_from_uri("file:///a/../etc/shadow"), None);
    assert_eq!(path_from_uri("file:///a/%zz"), None);
}

#[test]
fn sniffs_pictures() {
    assert_eq!(image_extension(b"\x89PNG\r\n\x1a\nrest"), Some("png"));
    assert_eq!(image_extension(&[0xff, 0xd8, 0xff, 0xe0]), Some("jpg"));
    assert_eq!(image_extension(b"RIFF\0\0\0\0WEBPVP8 "), Some("webp"));
    assert_eq!(image_extension(b"GIF89a"), None);
}

#[test]
fn finds_the_pictures_folder() {
    let dir = scratch("dirs");
    let home = Path::new("/home/u");
    assert_eq!(pictures_dir(home, &dir), home.join("Pictures"));
    fs::write(
        dir.join("user-dirs.dirs"),
        "# comment\nXDG_PICTURES_DIR=\"$HOME/Bilder\"\n",
    )
    .unwrap();
    assert_eq!(pictures_dir(home, &dir), home.join("Bilder"));
    fs::write(dir.join("user-dirs.dirs"), "XDG_PICTURES_DIR=\"$HOME/\"\n").unwrap();
    assert_eq!(pictures_dir(home, &dir), home.join("Pictures"));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn formats_utc() {
    assert_eq!(utc_timestamp(0), "1970-01-01 00:00:00");
    assert_eq!(utc_timestamp(1_791_186_489), "2026-10-05 07:48:09");
    assert_eq!(utc_timestamp(951_782_400), "2000-02-29 00:00:00");
}

#[test]
fn keeps_screenshots_without_overwriting() {
    let dir = scratch("shots");
    let capture = dir.join("screen-1.png");
    fs::write(&capture, b"png").unwrap();
    let first = keep_screenshot(&capture, &dir).unwrap();
    let second = keep_screenshot(&capture, &dir).unwrap();
    assert_ne!(first, second);
    assert_eq!(fs::read(second).unwrap(), b"png");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn installs_one_wallpaper_at_a_time() {
    let dir = scratch("walls");
    let picture = dir.join("from-app");
    fs::write(&picture, b"\x89PNG\r\n\x1a\npixels").unwrap();
    let walls = dir.join("wallpapers");
    fs::create_dir_all(&walls).unwrap();
    fs::write(walls.join("portal-1.jpg"), b"old").unwrap();
    fs::write(walls.join("mine.png"), b"keep").unwrap();
    let installed = install_wallpaper(&picture, &walls).unwrap();
    assert_eq!(installed.extension().unwrap(), "png");
    assert!(!walls.join("portal-1.jpg").exists());
    assert!(walls.join("mine.png").exists());
    fs::write(&picture, b"GIF89a").unwrap();
    assert!(install_wallpaper(&picture, &walls).is_err());
    fs::remove_dir_all(&dir).unwrap();
}
