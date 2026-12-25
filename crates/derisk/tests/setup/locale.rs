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
fn layouts_come_from_the_layout_section_of_base_lst() {
    let base = "! model\n  pc105           Generic 105-key PC\n\n! layout\n  us              English (US)\n  de              German\n  sk              Slovak\n\n! variant\n  chr             us: Cherokee\n";
    let layouts = locale::layouts(base);
    let seen: Vec<(&str, &str)> = layouts
        .iter()
        .map(|l| (l.name.as_str(), l.description.as_str()))
        .collect();
    assert_eq!(
        seen,
        [("us", "English (US)"), ("de", "German"), ("sk", "Slovak")]
    );
}

#[test]
fn saved_keyboard_becomes_xkb_defaults() {
    let conf = "# Written by systemd-localed(8)\nSection \"InputClass\"\n        Identifier \"system-keyboard\"\n        MatchIsKeyboard \"on\"\n        Option \"XkbLayout\" \"de,ru\"\n        Option \"XkbOptions\" \"grp:alt_shift_toggle\"\nEndSection\n";
    let keyboard = locale::parse_x11_keyboard(conf);
    assert_eq!(
        keyboard,
        Keyboard {
            layout: "de,ru".into(),
            variant: String::new(),
            options: "grp:alt_shift_toggle".into(),
        }
    );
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
