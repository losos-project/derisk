//! Which input devices are touchscreens.

use std::path::PathBuf;

use derisk_sys::{Touchscreens, fs};

/// A folder like `/sys/class/input`.
struct Inputs(PathBuf);

impl Inputs {
    fn new(name: &str) -> Self {
        let dir = format!("derisk-touch-{name}-{}", derisk_sys::process::id());
        let dir = std::env::temp_dir().join(dir);
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    /// Connects a device with what the kernel writes of it.
    fn connect(&self, name: &str, properties: &str, abs: &str, key: &str) {
        let device = self.0.join(name);
        fs::create_dir_all(device.join("capabilities")).unwrap();
        for (file, words) in [
            ("properties", properties),
            ("capabilities/abs", abs),
            ("capabilities/key", key),
        ] {
            fs::write(device.join(file), format!("{words}\n")).unwrap();
        }
    }
}

impl Drop for Inputs {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn follows_a_touchscreen_that_comes_and_goes() {
    let inputs = Inputs::new("follows");
    inputs.connect(
        "input0",
        "0",
        "0",
        "100000000 3803078f800d001 feffffdfffefffff fffffffffffffffe",
    );
    let mut screens = Touchscreens::at(&inputs.0);
    assert!(!screens.connected());
    assert!(!screens.poll());

    inputs.connect("input7", "2", "260800000000003", "400 0 0 0 0 0");
    assert!(screens.poll());
    assert!(screens.connected());
    assert!(!screens.poll());

    fs::remove_dir_all(inputs.0.join("input7")).unwrap();
    assert!(screens.poll());
    assert!(!screens.connected());
}

#[test]
fn a_resistive_screen_is_one_too() {
    let inputs = Inputs::new("resistive");
    inputs.connect("input0", "2", "1000003", "400 0 0 0 0 0");
    assert!(Touchscreens::at(&inputs.0).connected());
}

#[test]
fn a_touchpad_a_drawing_tablet_and_a_virtual_mouse_are_none() {
    let inputs = Inputs::new("none");
    // A touchpad follows fingers, but not where the picture is.
    inputs.connect("input0", "5", "2e0800000000003", "e520 10000 0 0 0 0");
    // A display that only a pen writes on.
    inputs.connect("input1", "2", "1000d000003", "1c03 0 0 0 0 0");
    // What QEMU gives a guest to point with.
    inputs.connect("input2", "0", "3", "70000 0 0 0 0");
    assert!(!Touchscreens::at(&inputs.0).connected());
}

#[test]
fn nothing_listed_is_no_touchscreen() {
    assert!(!Touchscreens::at("/nonexistent").connected());
}
