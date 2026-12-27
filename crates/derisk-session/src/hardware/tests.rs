//! Hardware-key routing: consumed, swallowed, and Print's screenshot.

use derisk_services::hardware::{Hardware, Media};
use mcsapi_compositor::{Command, KeyInput, KeyRoute, Keysym, Modifiers, Shell as _};

use super::{KeyAction, map};
use crate::{Options, Session};

fn press(sym: Keysym) -> KeyInput {
    KeyInput {
        sym,
        text: None,
        pressed: true,
        mods: Modifiers::default(),
    }
}

fn release(sym: Keysym) -> KeyInput {
    KeyInput {
        pressed: false,
        ..press(sym)
    }
}

fn desk() -> Session {
    let mut session = Session::new(&Options {
        size: (1920, 1080),
        ..Options::default()
    });
    session.map_window("files", "Files");
    session
}

#[test]
fn xf86_keys_map_to_hardware_actions() {
    let hw = KeyAction::Hardware;
    assert_eq!(
        map(Keysym::XF86_AudioLowerVolume),
        Some(hw(Hardware::Volume { down: true }))
    );
    assert_eq!(
        map(Keysym::XF86_AudioRaiseVolume),
        Some(hw(Hardware::Volume { down: false }))
    );
    assert_eq!(map(Keysym::XF86_AudioMute), Some(hw(Hardware::Mute)));
    assert_eq!(map(Keysym::XF86_AudioMicMute), Some(hw(Hardware::MicMute)));
    assert_eq!(
        map(Keysym::XF86_MonBrightnessDown),
        Some(hw(Hardware::Brightness { down: true }))
    );
    assert_eq!(
        map(Keysym::XF86_MonBrightnessUp),
        Some(hw(Hardware::Brightness { down: false }))
    );
    assert_eq!(
        map(Keysym::XF86_KbdBrightnessDown),
        Some(hw(Hardware::KbdBrightness { down: true }))
    );
    assert_eq!(
        map(Keysym::XF86_KbdBrightnessUp),
        Some(hw(Hardware::KbdBrightness { down: false }))
    );
    assert_eq!(
        map(Keysym::XF86_KbdLightOnOff),
        Some(hw(Hardware::KbdToggle))
    );
    assert_eq!(
        map(Keysym::XF86_AudioPlay),
        Some(hw(Hardware::Media(Media::PlayPause)))
    );
    assert_eq!(
        map(Keysym::XF86_AudioPause),
        Some(hw(Hardware::Media(Media::Pause)))
    );
    assert_eq!(
        map(Keysym::XF86_AudioStop),
        Some(hw(Hardware::Media(Media::Stop)))
    );
    assert_eq!(
        map(Keysym::XF86_AudioNext),
        Some(hw(Hardware::Media(Media::Next)))
    );
    assert_eq!(
        map(Keysym::XF86_AudioPrev),
        Some(hw(Hardware::Media(Media::Previous)))
    );
    assert_eq!(
        map(Keysym::XF86_TouchpadToggle),
        Some(hw(Hardware::Touchpad { on: None }))
    );
    assert_eq!(
        map(Keysym::XF86_TouchpadOn),
        Some(hw(Hardware::Touchpad { on: Some(true) }))
    );
    assert_eq!(
        map(Keysym::XF86_TouchpadOff),
        Some(hw(Hardware::Touchpad { on: Some(false) }))
    );
    assert_eq!(map(Keysym::XF86_Display), Some(hw(Hardware::Display)));
    assert_eq!(map(Keysym::Print), Some(KeyAction::Screenshot));
    assert_eq!(map(Keysym::Sys_Req), Some(KeyAction::Screenshot));
    assert_eq!(map(Keysym::a), None);
}

#[test]
fn hardware_presses_are_consumed_and_releases_are_swallowed() {
    let mut session = desk();
    let volume = Keysym::XF86_AudioRaiseVolume;
    assert_eq!(session.key(&press(volume)), KeyRoute::Consume);
    assert_eq!(session.swallowed, [volume]);
    assert_eq!(session.key(&release(volume)), KeyRoute::Consume);
    assert_eq!(session.swallowed, [] as [mcsapi_compositor::Keysym; 0]);
    assert_eq!(session.key(&press(Keysym::a)), KeyRoute::Client);
}

#[test]
fn print_takes_a_screenshot_and_mute_does_not_repeat() {
    assert!(KeyAction::Hardware(Hardware::Volume { down: true }).repeats());
    assert!(!KeyAction::Hardware(Hardware::Mute).repeats());
    assert!(!KeyAction::Screenshot.repeats());
    let mut session = desk();
    assert_eq!(session.key(&press(Keysym::Print)), KeyRoute::Consume);
    assert!(
        session
            .take_commands()
            .iter()
            .any(|c| matches!(c, Command::CaptureWith { .. }))
    );
}

#[test]
fn volume_repeats_while_held_and_works_over_a_dialog() {
    let mut session = desk();
    let volume = Keysym::XF86_AudioLowerVolume;
    assert_eq!(session.key(&press(volume)), KeyRoute::Consume);
    assert_eq!(session.key(&press(volume)), KeyRoute::Consume);
    assert_eq!(session.swallowed, [volume]);
    session.choices.push(crate::dialogs::Choice {
        title: "Share".into(),
        options: vec!["Screen".into()],
        reply: std::sync::mpsc::channel().0,
    });
    assert_eq!(
        session.key(&press(Keysym::XF86_AudioMute)),
        KeyRoute::Consume
    );
    assert_eq!(session.key(&press(Keysym::Escape)), KeyRoute::Consume);
}
