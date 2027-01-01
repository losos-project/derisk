//! Hardware-key backends without a seat or a player.

use std::path::PathBuf;

use super::*;

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("derisk-hw-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn led(class: &std::path::Path, name: &str, max: u32, level: u32) {
    let dir = class.join(name);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("max_brightness"), format!("{max}\n")).unwrap();
    std::fs::write(dir.join("brightness"), format!("{level}\n")).unwrap();
}

#[test]
fn volume_argv_steps_the_sink_and_toggles_mute() {
    assert_eq!(
        volume_argv(Hardware::Volume { down: true }).unwrap()[1..],
        ["set-volume", "@DEFAULT_AUDIO_SINK@", "5%-"]
    );
    let up = volume_argv(Hardware::Volume { down: false }).unwrap();
    assert!(up.contains(&"5%+".into()) && up.contains(&"-l".into()));
    assert_eq!(
        volume_argv(Hardware::Mute).unwrap()[1..],
        ["set-mute", "@DEFAULT_AUDIO_SINK@", "toggle"]
    );
    assert_eq!(
        volume_argv(Hardware::MicMute).unwrap()[1..],
        ["set-mute", "@DEFAULT_AUDIO_SOURCE@", "toggle"]
    );
    assert!(volume_argv(Hardware::Display).is_none());
}

#[test]
fn brightness_steps_five_percent_and_stops_at_the_ends() {
    assert_eq!(step_level(50, 100, false), 55);
    assert_eq!(step_level(50, 100, true), 45);
    assert_eq!(step_level(0, 100, true), 0);
    assert_eq!(step_level(100, 100, false), 100);
    assert_eq!(step_level(1, 2, false), 2);
}

#[test]
fn what_changed_is_read_back() {
    assert_eq!(Change::percent(1, 3), 33);
    assert_eq!(Change::percent(7, 7), 100);
    let loud = |percent, muted| Some(Change::Volume { percent, muted });
    let up = Hardware::Volume { down: false };
    assert_eq!(Change::heard(up, "Volume: 0.45\n"), loud(45, false));
    assert_eq!(
        Change::heard(Hardware::Mute, "Volume: 1.00 [MUTED]\n"),
        loud(100, true)
    );
    assert_eq!(
        Change::heard(Hardware::MicMute, "Volume: 0.80 [MUTED]\n"),
        Some(Change::Microphone(false))
    );
    assert_eq!(Change::heard(up, "no such object"), None);
}

#[test]
fn keyboard_light_steps_toggles_and_is_absent() {
    let class = temp("kbd");
    led(&class, "tpacpi::kbd_backlight", 2, 0);
    led(&class, "input3::capslock", 1, 0);
    let (name, on, max) = kbd::next(&class, None).unwrap();
    assert_eq!((name.as_str(), on, max), ("tpacpi::kbd_backlight", 2, 2));
    std::fs::write(class.join(name).join("brightness"), "2").unwrap();
    assert_eq!(kbd::next(&class, None).unwrap().1, 0);
    assert_eq!(kbd::next(&class, Some(true)).unwrap().1, 1);
    assert!(kbd::next(&temp("none"), None).is_none());
}

#[test]
fn mpris_picks_a_player_and_names_the_method() {
    let listed = r#"as 3 "org.freedesktop.DBus" "org.mpris.MediaPlayer2.spotify" "org.mpris.MediaPlayer2.Player""#;
    let names = mpris_names(listed);
    assert_eq!(names, ["org.mpris.MediaPlayer2.spotify"]);
    assert_eq!(pick_player(&names), Some("org.mpris.MediaPlayer2.spotify"));
    let argv = mpris_call_argv(names[0].as_str(), Media::Next.method());
    assert_eq!(argv[6], "Next");
    assert!(pick_player(&[]).is_none());
}

#[test]
fn touchpad_toggle_writes_inhibited() {
    let devices = "\
I: Bus=0011
N: Name=\"SynPS/2 Synaptics TouchPad\"
H: Handlers=mouse1 event5

I: Bus=0011
N: Name=\"AT Translated Set 2 keyboard\"
H: Handlers=sysrq kbd event0
";
    assert_eq!(touchpad_event(devices), Some("event5"));
    let class = temp("input");
    let node = class.join("event5").join("device");
    std::fs::create_dir_all(&node).unwrap();
    std::fs::write(node.join("inhibited"), "0\n").unwrap();
    assert_eq!(set_touchpad(devices, &class, None).unwrap(), Some(false));
    assert_eq!(
        std::fs::read_to_string(node.join("inhibited")).unwrap(),
        "1"
    );
    assert_eq!(
        set_touchpad(devices, &class, Some(true)).unwrap(),
        Some(true)
    );
    assert!(
        set_touchpad("N: Name=\"keyboard\"\n", &class, None)
            .unwrap()
            .is_none()
    );
}

#[test]
fn display_cycle_is_a_no_op() {
    display::cycle();
    assert_eq!(apply(Hardware::Display), Ok(None));
}
