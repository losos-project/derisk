use derisk_install::locale::Region;

use super::{Layout, Usual};

const REGISTRY: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE xkbConfigRegistry SYSTEM "xkb.dtd">
<xkbConfigRegistry version="1.1">
  <layoutList>
    <layout>
      <configItem>
        <name>sk</name>
        <shortDescription>sk</shortDescription>
        <description>Slovak</description>
        <countryList><iso3166Id>SK</iso3166Id></countryList>
        <languageList><iso639Id>slk</iso639Id></languageList>
      </configItem>
      <variantList>
        <variant>
          <configItem>
            <name>qwerty</name>
            <description>Slovak (QWERTY)</description>
          </configItem>
        </variant>
      </variantList>
    </layout>
    <layout>
      <configItem>
        <name>ca</name>
        <description>French (Canada)</description>
        <countryList><iso3166Id>CA</iso3166Id></countryList>
        <languageList><iso639Id>fra</iso639Id></languageList>
      </configItem>
      <variantList>
        <variant>
          <configItem>
            <name>eng</name>
            <description>English (Canada)</description>
            <languageList><iso639Id>eng</iso639Id></languageList>
          </configItem>
        </variant>
      </variantList>
    </layout>
  </layoutList>
</xkbConfigRegistry>"#;

#[test]
fn variants_are_listed_beside_their_layouts() {
    let layouts = Layout::list(REGISTRY);
    let seen: Vec<_> = layouts
        .iter()
        .map(|l| {
            let (language, country) = (l.languages.join(","), l.countries.join(","));
            (l.description.as_str(), l.code(), language, country)
        })
        .collect();
    let row = |description, code: &str, language: &str, country: &str| {
        (description, code.into(), language.into(), country.into())
    };
    assert_eq!(
        seen,
        [
            row("English (Canada)", "ca eng", "eng", "CA"),
            row("French (Canada)", "ca", "fra", "CA"),
            row("Slovak", "sk", "slk", "SK"),
            row("Slovak (QWERTY)", "sk qwerty", "slk", "SK"),
        ]
    );
    assert_eq!(Layout::list("not a registry"), Vec::new());
}

/// Every language LosOS installs, with the layouts of the system running
/// this test.
#[test]
fn each_language_has_its_layout_with_y_and_z_as_on_qwerty() {
    let layouts = Layout::installed();
    assert!(!layouts.is_empty(), "no xkeyboard-config to test with");
    let usual = Usual::among(&layouts);
    let wrong: Vec<String> = [
        // QWERTZ countries.
        ("ces CZ", "cz qwerty"),
        ("deu AT", "de qwerty"),
        ("deu CH", "de qwerty"),
        ("deu DE", "de qwerty"),
        // The plain `qwerty` also moves 0 and Í, for a US keyboard of 101 keys.
        ("hun HU", "hu 102_qwerty_comma_dead"),
        ("slk SK", "sk qwerty"),
        // Their usual layouts have Y and Z there, or are AZERTY.
        ("dan DK", "dk"),
        ("eng AU", "au"),
        ("eng CA", "ca eng"),
        ("eng GB", "gb"),
        ("eng IE", "ie"),
        ("eng US", "us"),
        ("spa ES", "es"),
        ("spa MX", "latam"),
        ("fin FI", "fi"),
        ("fra CA", "ca"),
        ("fra FR", "fr"),
        ("ita IT", "it"),
        ("jpn JP", "jp"),
        ("kor KR", "kr"),
        ("nob NO", "no"),
        ("nld NL", "nl"),
        ("pol PL", "pl"),
        ("por BR", "br"),
        ("por PT", "pt"),
        ("ron RO", "ro"),
        ("swe SE", "se"),
        ("tur TR", "tr"),
        ("zho CN", "cn"),
        ("zho TW", "tw"),
        // No Latin letters, and a user name has no others.
        ("ell GR", "us"),
        ("rus RU", "us"),
        ("ukr UA", "us"),
        // Nothing known.
        ("", "us"),
    ]
    .into_iter()
    .filter_map(|(region, code)| {
        let region = Region::parse(&region.replace(' ', "\n"));
        let found = usual.of(&region).map(|i| layouts[i].code());
        (found.as_deref() != Some(code)).then(|| format!("{region:?}: {found:?}, not {code}"))
    })
    .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// What Caps Lock switches between, for the layout picked first.
#[test]
fn a_second_layout_types_english_or_the_language_itself() {
    let layouts = Layout::installed();
    let usual = Usual::among(&layouts);
    let typed = |region: &str, code: &str| {
        let region = Region::parse(&region.replace(' ', "\n"));
        let picked = layouts.iter().find(|l| l.code() == code).expect(code);
        let typed = usual.typed(&region, picked);
        typed.iter().map(|l| l.code()).collect::<Vec<_>>()
    };
    assert_eq!(typed("slk SK", "sk qwerty"), ["sk qwerty", "us"]);
    // English already.
    assert_eq!(typed("eng US", "us"), ["us"]);
    assert_eq!(typed("eng GB", "gb"), ["gb"]);
    // No Latin letters, whichever of the two was picked.
    assert_eq!(typed("ell GR", "us"), ["us", "gr"]);
    assert_eq!(typed("ell GR", "gr"), ["us", "gr"]);
}
