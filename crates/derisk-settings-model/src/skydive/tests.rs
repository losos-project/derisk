use super::{ActionSpeed, PillPlace, SkydivePrefs};
use crate::Settings;

#[test]
fn they_survive_the_settings_file() {
    let settings = Settings {
        skydive: SkydivePrefs {
            speed: ActionSpeed::Fast,
            instructions: "Use Mail # not \\ webmail\nAsk me first".to_owned(),
            shortcut: None,
            pill: Some(PillPlace { x: 0, y: 1000 }),
        },
        ..Settings::default()
    };
    let (read, warnings) = Settings::parse(&settings.to_text());
    assert_eq!(read.skydive, settings.skydive);
    assert!(warnings.is_empty(), "{warnings:?}");
    let defaults = Settings::default();
    assert_eq!(Settings::parse(&defaults.to_text()).0, defaults);
}

#[test]
fn what_cannot_be_leaves_the_default() {
    let text = "skydive.speed = warp\nskydive.pill = 5,2000\nskydive.shortcut = a\n\
                skydive.shortcut = Super+W Left\nskydive.color = red\n";
    let (read, warnings) = Settings::parse(text);
    assert_eq!(read.skydive, SkydivePrefs::default());
    assert_eq!(warnings.len(), 5);
    assert_eq!(read.skydive.shortcut_text(), "Super+Shift+Space");
}
