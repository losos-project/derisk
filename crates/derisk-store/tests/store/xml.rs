//! Reading an AppStream catalogue.

use derisk_store::appstream::{self, Block, Kind, Language};

use super::{FIXTURE, components};

#[test]
fn reads_what_the_store_shows_and_nothing_else() {
    let all = components("en_US.UTF-8");
    let paint = &all[0];
    assert_eq!(paint.id, "org.example.Paint");
    assert_eq!(paint.kind, Kind::Desktop);
    assert_eq!(paint.name, "Paint");
    assert_eq!(paint.summary, "Draw & paint pictures");
    // <developer><name> wins over the older developer_name.
    assert_eq!(paint.developer, "Example Studio");
    assert_eq!(paint.license, "GPL-3.0-or-later");
    assert_eq!(
        paint.description,
        [
            Block::Paragraph("Paint is a simple painting program.".into()),
            Block::Item("Brushes".into()),
            Block::Item("Layers — many".into()),
        ]
    );
    assert_eq!(paint.categories, ["Graphics", "RasterGraphics", "GTK"]);
    assert_eq!(paint.keywords, ["drawing", "sketch"]);
    // The 64 px cached icon, not the HiDPI copy, the stock name or the URL.
    assert_eq!(paint.icon, Some(("org.example.Paint.png".into(), 64)));
    assert_eq!(
        paint.launchable.as_deref(),
        Some("org.example.Paint.desktop")
    );
    assert_eq!(
        paint.bundle.as_deref(),
        Some("app/org.example.Paint/x86_64/stable")
    );
    assert!(paint.verified);
    assert_eq!(
        paint.urls,
        [
            (
                "homepage".to_owned(),
                "https://example.org/paint".to_owned()
            ),
            (
                "bugtracker".to_owned(),
                "https://example.org/paint/issues".to_owned()
            ),
        ]
    );
    let versions: Vec<&str> = paint.releases.iter().map(|r| r.version.as_str()).collect();
    assert_eq!(versions, ["2.0", "1.9", "1.0"]);
    assert_eq!(paint.releases[0].timestamp, Some(1_790_000_000));
    assert_eq!(
        paint.releases[0].notes,
        [Block::Paragraph("Layers.".into())]
    );
    // An empty <release/> is a release, from its date.
    assert!(paint.releases[1].development);
    assert_eq!(
        paint.releases[1].timestamp,
        appstream::parse_date("2026-01-02")
    );
    assert_eq!(paint.releases[2].notes, [Block::Paragraph("First.".into())]);
    assert_eq!(all.len(), 8);
    assert_eq!(all[4].kind, Kind::Console);
    // The older name of an app with a window, which Firefox still has.
    assert_eq!(all[5].kind, Kind::Desktop);
    assert_eq!(all[6].kind, Kind::Other);
}

#[test]
fn picks_the_persons_language_and_falls_back_to_untranslated() {
    let german = &components("de_DE.UTF-8")[0];
    assert_eq!(german.name, "Malen");
    assert_eq!(german.summary, "Bilder malen");
    assert_eq!(
        german.description,
        [Block::Paragraph("Malen ist ein Malprogramm.".into())]
    );
    assert_eq!(german.keywords, ["zeichnen"]);
    assert_eq!(
        german.releases[0].notes,
        [Block::Paragraph("Ebenen.".into())]
    );
    // Untranslated where there is nothing in the language.
    assert_eq!(
        german.releases[2].notes,
        [Block::Paragraph("First.".into())]
    );
    // The exact locale beats the language alone; an unknown one falls back.
    assert_eq!(components("pt_BR")[0].name, "Pintar");
    assert_eq!(components("pt_PT")[0].name, "Paint");
    assert_eq!(components("fr")[0].name, "Paint");
}

#[test]
fn reads_what_a_page_shows_of_an_app() {
    let paint = &components("C")[0];
    // The size the store shows, or as its maker sent it when that is all.
    assert_eq!(
        paint.screenshots,
        [
            "https://dl.flathub.org/1_752.png",
            "https://dl.flathub.org/2_orig.png",
        ]
    );
    assert_eq!(
        components("de")[0].screenshots[0],
        "https://dl.flathub.org/1_de.png"
    );
    assert_eq!(paint.verified_by.to_string(), "painter on GitHub");
    // The highest age of all it has.
    assert_eq!(paint.age, Some(13));
    let blaster = &components("C")[1];
    assert_eq!(blaster.age, None);
    assert_eq!(blaster.verified_by.to_string(), "");
}

#[test]
fn reads_a_gzipped_catalogue() {
    use std::io::Write;
    let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    gz.write_all(FIXTURE.as_bytes()).unwrap();
    let bytes = gz.finish().unwrap();
    let all = appstream::parse(bytes.as_slice(), &Language::default()).unwrap();
    assert_eq!(all.len(), 8);
}

#[test]
fn dates_are_days_since_1970() {
    assert_eq!(appstream::parse_date("1970-01-01"), Some(0));
    assert_eq!(appstream::parse_date("2026-10-17"), Some(1_792_195_200));
    assert_eq!(
        appstream::parse_date("2024-02-29T10:00:00Z"),
        Some(1_709_164_800)
    );
    assert_eq!(appstream::parse_date("2024-13-01"), None);
    assert_eq!(appstream::parse_date("soon"), None);
}
