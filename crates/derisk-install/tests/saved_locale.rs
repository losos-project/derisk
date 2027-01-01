//! What a session is given of the language that the setup saved.

use derisk_install::locale::SavedLocale;

#[test]
fn the_language_and_its_parts_are_passed_on() {
    let conf = "# Written by systemd-localed(8)\nLANG=sk_SK.UTF-8\nLC_TIME=\"en_GB.UTF-8\"\n";
    assert_eq!(
        SavedLocale::parse(conf).environment(),
        ["LANG=sk_SK.UTF-8", "LC_TIME=en_GB.UTF-8"]
    );
}

#[test]
fn nothing_else_in_the_file_reaches_a_session() {
    let conf = "LD_PRELOAD=/tmp/x.so\nPATH=/tmp\nLANG=\n#LANG=de_DE.UTF-8\nLANGUAGE=sk:cs\n\n";
    assert_eq!(SavedLocale::parse(conf).environment(), ["LANGUAGE=sk:cs"]);
}
