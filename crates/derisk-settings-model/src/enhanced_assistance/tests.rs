use super::{ActionSpeed, EnhancedAssistancePrefs, PillPlace};
use crate::Settings;

#[test]
fn they_survive_the_settings_file() {
    let settings = Settings {
        enhanced_assistance: EnhancedAssistancePrefs {
            speed: ActionSpeed::Fast,
            instructions: "Use Mail # not \\ webmail\nAsk me first".to_owned(),
            shortcut: None,
            pill: Some(PillPlace { x: 0, y: 1000 }),
        },
        ..Settings::default()
    };
    let (read, warnings) = Settings::parse(&settings.to_text());
    assert_eq!(read.enhanced_assistance, settings.enhanced_assistance);
    assert!(warnings.is_empty(), "{warnings:?}");
    let defaults = Settings::default();
    assert_eq!(Settings::parse(&defaults.to_text()).0, defaults);
}

#[test]
fn what_cannot_be_leaves_the_default() {
    let text = "enhanced_assistance.speed = warp\n\
                enhanced_assistance.pill = 5,2000\n\
                enhanced_assistance.shortcut = a\n\
                enhanced_assistance.shortcut = Super+W Left\n\
                enhanced_assistance.color = red\n";
    let (read, warnings) = Settings::parse(text);
    assert_eq!(read.enhanced_assistance, EnhancedAssistancePrefs::default());
    assert_eq!(warnings.len(), 5);
    assert_eq!(
        read.enhanced_assistance.shortcut_text(),
        "Super+Shift+Space"
    );
}

#[test]
fn settings_saved_as_skydive_are_kept_under_the_new_name() {
    let text = "skydive.speed = fast\nskydive.instructions = Use Danube\n\
                skydive.shortcut = none\nskydive.pill = 5,900\n";
    let (read, warnings) = Settings::parse(text);
    assert!(warnings.is_empty(), "{warnings:?}");
    let expected = EnhancedAssistancePrefs {
        speed: ActionSpeed::Fast,
        instructions: "Use Danube".to_owned(),
        shortcut: None,
        pill: Some(PillPlace { x: 5, y: 900 }),
    };
    assert_eq!(read.enhanced_assistance, expected);
    let saved = read.to_text();
    assert!(!saved.contains("skydive"), "{saved}");
    assert_eq!(Settings::parse(&saved).0, read);
}
