//! The theme a program gets, from a settings file and a list of devices.

use super::*;

/// A folder of a test's own, gone after it.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let dir = format!("derisk-gpui-{name}-{}", std::process::id());
        let dir = std::env::temp_dir().join(dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    /// Lists a touchscreen as the kernel does.
    fn touchscreen(&self) {
        let device = self.0.join("input0");
        std::fs::create_dir_all(device.join("capabilities")).unwrap();
        std::fs::write(device.join("properties"), "2\n").unwrap();
        let abs = device.join("capabilities/abs");
        std::fs::write(abs, "260800000000003\n").unwrap();
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn follows_the_settings_file() {
    let dir = Folder::new("watch");
    dir.touchscreen();
    let path = dir.0.join("settings.conf");
    let watch = ThemeWatch::new(Some(path.clone()), Library::new([dir.0.clone()]));
    let mut watch = watch.on(Touchscreens::at(&dir.0));
    assert_eq!(watch.poll(), Some(Theme::dark()));
    assert_eq!(watch.poll(), None);

    std::fs::write(&path, "appearance.scheme = light\n").unwrap();
    let theme = watch.poll().expect("the file appeared");
    assert_eq!(theme.scheme, mcsapi_theme::Scheme::Light);
    assert_eq!(watch.poll(), None);
}

#[test]
fn is_compact_until_a_touchscreen_is_there() {
    let dir = Folder::new("touch");
    let mut watch = ThemeWatch::unset().on(Touchscreens::at(&dir.0));
    assert_eq!(watch.poll(), Some(Theme::default().compact()));
    assert_eq!(watch.poll(), None);

    dir.touchscreen();
    assert_eq!(watch.poll(), Some(Theme::default()));
    assert_eq!(watch.poll(), None);

    std::fs::remove_dir_all(dir.0.join("input0")).unwrap();
    assert_eq!(watch.poll(), Some(Theme::default().compact()));
}
