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
