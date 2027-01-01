//! Languages, keyboard layouts and time zones.

use derisk::locale::{self, Keyboard};

#[test]
fn languages_are_utf8_locales_by_native_name() {
    let list = "C.UTF-8\nde_DE.UTF-8\nen_US.UTF-8\nsk_SK.utf8\ncs_CZ.UTF-8\nfr_FR\nxx_YY.UTF-8\n";
    let languages = locale::languages(list);
    let names: Vec<&str> = languages.iter().map(|l| l.name.as_str()).collect();
    // Čeština sorts with the Cs, not after the Zs; an unknown locale shows
    // under its code; C and non-UTF-8 locales are left out.
    assert_eq!(
        names,
        [
            "Čeština",
            "Deutsch (Deutschland)",
            "English (United States)",
            "Slovenčina",
            "xx_YY.UTF-8"
        ]
    );
    // glibc's `locale -a` spelling, as NixOS lists them, written the way
    // localectl and homectl are given a locale; a modifier is kept.
    let glibc = locale::languages("C.utf8\nen_US.utf8\nsk_SK.utf8\nsr_RS.utf8@latin\nPOSIX\n");
    let codes: Vec<&str> = glibc.iter().map(|l| l.locale.as_str()).collect();
    assert_eq!(codes, ["en_US.UTF-8", "sk_SK.UTF-8", "sr_RS.UTF-8@latin"]);
    assert_eq!(
        locale::language_name("de_DE.UTF-8@euro"),
        Some("Deutsch (Deutschland)")
    );
}

#[test]
fn saved_keyboard_becomes_xkb_defaults() {
    let conf = "# Written by systemd-localed(8)\nSection \"InputClass\"\n        Identifier \"system-keyboard\"\n        MatchIsKeyboard \"on\"\n        Option \"XkbLayout\" \"de,ru\"\n        Option \"XkbOptions\" \"grp:alt_shift_toggle\"\nEndSection\n";
    let keyboard = locale::parse_x11_keyboard(conf);
    assert_eq!(keyboard.layout, "de,ru");
    assert_eq!(keyboard.variant, "");
    assert_eq!(keyboard.options, "grp:alt_shift_toggle");
    assert_eq!(
        locale::xkb_environment(&keyboard).collect::<Vec<_>>(),
        [
            "XKB_DEFAULT_LAYOUT=de,ru",
            "XKB_DEFAULT_OPTIONS=grp:alt_shift_toggle"
        ]
    );
    assert_eq!(locale::xkb_environment(&Keyboard::default()).count(), 0);
}

#[test]
fn caps_lock_switches_several_layouts_and_stays_itself_with_one() {
    let one = Keyboard::default().with_groups(&[("sk".into(), "qwerty".into())]);
    assert_eq!(one.session_options(), "");
    assert_eq!(
        one.save_argv(),
        ["localectl", "set-x11-keymap", "sk", "", "qwerty"]
    );
    let groups = [("sk".into(), "qwerty".into()), ("us".into(), String::new())];
    let two = one.with_groups(&groups);
    assert_eq!(two.groups(), groups);
    assert_eq!(
        two.save_argv(),
        ["localectl", "set-x11-keymap", "sk,us", "", "qwerty,"]
    );
    assert_eq!(
        locale::xkb_environment(&two).collect::<Vec<_>>(),
        [
            "XKB_DEFAULT_LAYOUT=sk,us",
            "XKB_DEFAULT_VARIANT=qwerty,",
            "XKB_DEFAULT_OPTIONS=grp:caps_toggle"
        ]
    );
    // Options about something else stay.
    let mut compose = two;
    compose.options = "compose:ralt".into();
    assert_eq!(compose.session_options(), "compose:ralt,grp:caps_toggle");
    let last = compose.save_argv().pop();
    assert_eq!(last.as_deref(), Some("compose:ralt"));
}

#[test]
fn time_zones_read_and_match_by_city() {
    assert_eq!(
        locale::time_zone_label("America/Argentina/Buenos_Aires"),
        "Buenos Aires, America, Argentina"
    );
    assert_eq!(locale::time_zone_label("UTC"), "UTC");
    assert!(locale::matches(
        "Bratislava, Europe Europe/Bratislava",
        "brat eur"
    ));
    assert!(!locale::matches("Berlin, Europe", "brat"));
    assert_eq!(
        locale::time_zone_of(std::path::Path::new("/etc/zoneinfo/Europe/Bratislava")).as_deref(),
        Some("Europe/Bratislava")
    );
}
