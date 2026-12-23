use std::{
    fs,
    path::{Path, PathBuf},
    time::{Duration, SystemTime},
};

use derisk_viewer::{Axis, Gallery, Kind, Step, Zoom};

/// A folder of its own that goes away with the test.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let name = format!("derisk-viewer-{name}-{}", std::process::id());
        let path = std::env::temp_dir().join(name);
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    /// A file changed `age` seconds ago.
    fn file(&self, name: &str, age: u64) -> PathBuf {
        let path = self.0.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let file = fs::File::create(&path).unwrap();
        file.set_modified(SystemTime::now() - Duration::from_secs(age))
            .unwrap();
        path
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn turns_through_the_pictures_beside_the_open_one() {
    let folder = Folder::new("turn");
    let second = folder.file("Screenshot 15.29 (2).png", 0);
    let first = folder.file("Screenshot 15.29.png", 0);
    let photo = folder.file("beach.JPG", 0);
    folder.file("notes.txt", 0);
    folder.file(".hidden.png", 0);
    fs::create_dir(folder.0.join("folder.png")).unwrap();

    let mut gallery = Gallery::open(&first).unwrap().unwrap();
    assert_eq!((gallery.current(), gallery.place()), (&*first, (2, 3)));
    assert!(gallery.turn(Step::Next));
    assert_eq!(gallery.current(), second);
    assert!(!gallery.can(Step::Next) && !gallery.turn(Step::Next));
    assert!(gallery.turn(Step::First));
    assert_eq!(gallery.current(), photo);
    assert!(!gallery.can(Step::Previous));
    assert!(gallery.turn(Step::Last));
    assert_eq!(gallery.place(), (3, 3));
}

#[test]
fn opens_a_picture_whose_name_does_not_say_so() {
    let folder = Folder::new("name");
    let other = folder.file("a.png", 0);
    let path = folder.file("download", 0);
    let mut gallery = Gallery::open(&path).unwrap().unwrap();
    assert_eq!((gallery.current(), gallery.place()), (&*path, (2, 2)));
    gallery.turn(Step::Previous);
    assert_eq!(gallery.current(), other);
    assert!(Gallery::open(&folder.0.join("gone.png")).is_err());
}

#[test]
fn starts_at_the_newest_screenshot() {
    let home = Folder::new("home");
    assert!(Gallery::at_home(&home.0).is_none());
    let photo = home.file("Pictures/photo.jpg", 5);
    assert_eq!(Gallery::at_home(&home.0).unwrap().current(), photo);
    let newest = home.file("Pictures/Screenshots/a.png", 60);
    home.file("Pictures/Screenshots/b.png", 600);
    assert_eq!(Gallery::at_home(&home.0).unwrap().current(), newest);

    let empty = home.0.join("empty");
    fs::create_dir(&empty).unwrap();
    assert!(Gallery::open(&empty).unwrap().is_none());
}

#[test]
fn kinds_come_from_the_extension() {
    assert_eq!(Kind::of(Path::new("a/b.JPeG")), Some(Kind::Jpeg));
    assert_eq!(Kind::of(Path::new("a.png/b")), None);
}

#[test]
fn a_picture_fits_without_growing() {
    let fit = |picture, room| Zoom::Fit.scale(picture, room);
    assert!((fit([1920.0, 1080.0], [960.0, 1080.0]) - 0.5).abs() < f32::EPSILON);
    assert!((fit([32.0, 32.0], [960.0, 640.0]) - 1.0).abs() < f32::EPSILON);
}

#[test]
fn steps_stop_at_the_actual_size_and_at_the_ends() {
    assert_eq!(Zoom::stepped(0.9, 1.0), Zoom::ACTUAL);
    assert_eq!(Zoom::stepped(1.1, -1.0), Zoom::ACTUAL);
    assert_eq!(Zoom::stepped(1.0, 1.0), Zoom::Scale(1.25));
    assert_eq!(Zoom::stepped(15.0, 1.0), Zoom::Scale(16.0));
    assert_eq!(Zoom::stepped(0.02, -1.0), Zoom::Scale(0.02));
    assert_eq!(Zoom::percent(0.499), "50%");
}

#[test]
fn zooming_keeps_the_place_under_the_pointer() {
    let axis = Axis {
        room: 100.0,
        offset: -50.0,
    };
    // 30 in is 80 along a picture 200 long: 160 along one of 400.
    assert!((axis.zoomed(30.0, 200.0, 400.0) + 130.0).abs() < 0.001);
    // One that fits sits in the middle, and has nowhere to scroll.
    let fits = Axis {
        offset: 0.0,
        ..axis
    };
    assert!((fits.zoomed(50.0, 50.0, 200.0) + 50.0).abs() < 0.001);
    assert!(fits.zoomed(0.0, 200.0, 50.0).abs() < f32::EPSILON);
}
