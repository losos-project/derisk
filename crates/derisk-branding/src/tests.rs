use crate::Branding;

#[test]
fn a_system_without_a_brand_is_derisk() {
    let branding = Branding::parse("# nothing\nID=linux\nNAME=\nLOGO=\"\"\ngarbage\n");
    assert_eq!(branding, Branding::default());
    assert_eq!(branding.name(), "derisk");
    assert_eq!(branding.logo(64), None);
}

#[test]
fn a_brand_is_read_from_its_fields() {
    let branding = Branding::parse("NAME=\"Example OS\"\nDERISK_ACCENT=\"#ff8800\"\n");
    assert_eq!(branding.name(), "Example OS");
    assert_eq!(branding.accent(), Some("#ff8800"));
    assert_eq!(branding.wallpaper(), None);
}

#[test]
fn a_version_is_the_one_for_people_in_any_order() {
    let read = |text: &str| {
        let system = Branding::parse(text);
        [system.version(), system.build()].map(|value| value.map(str::to_owned))
    };
    let both = [Some("27.05 (Axolotl)".into()), Some("20270102.1".into())];
    let person = "VERSION=\"27.05 (Axolotl)\"\nIMAGE_VERSION=20270102.1\n";
    let machine = "VERSION_ID=27.05\nBUILD_ID=0a961f2\n";
    assert_eq!(read(&format!("{person}{machine}")), both);
    assert_eq!(read(&format!("{machine}{person}")), both);
    assert_eq!(read("BUILD_ID=rolling"), [None, Some("rolling".into())]);
}

#[test]
fn values_lose_their_quotes() {
    let name = |value: &str| Branding::parse(&format!("NAME={value}")).name().to_owned();
    assert_eq!(name("Fedora"), "Fedora");
    assert_eq!(name("\"LosOS Desktop\""), "LosOS Desktop");
    assert_eq!(name("'It costs $5'"), "It costs $5");
    assert_eq!(name(r#""a \"b\" \$c \\d""#), r#"a "b" $c \d"#);
}

#[test]
fn a_logo_can_be_a_file() {
    let file = std::env::temp_dir().join(format!("derisk-logo-{}.png", std::process::id()));
    let branding = Branding::parse(&format!("LOGO={}", file.display()));
    assert_eq!(branding.logo(64), None);
    std::fs::write(&file, "").unwrap();
    assert_eq!(branding.logo(64), Some(file.clone()));
    std::fs::remove_file(&file).unwrap();
}
