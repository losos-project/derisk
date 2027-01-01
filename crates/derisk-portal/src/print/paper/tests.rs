use super::*;

#[test]
fn a_sheet_has_the_size_its_name_says() {
    for (name, width, height) in [
        ("A4", 210.0, 297.0),
        ("A4.Borderless", 210.0, 297.0),
        ("100x150mm", 100.0, 150.0),
        ("4x6", 101.6, 152.4),
        ("4x6in", 101.6, 152.4),
        ("w288h432", 101.6, 152.4),
    ] {
        let paper = Paper::named(name).unwrap();
        let wrong = (paper.width() - width).abs() + (paper.height() - height).abs();
        assert!(wrong < 0.01, "{paper:?}");
    }
    for name in ["Custom", "wh", "x", "0x3mm", "infxinf", ""] {
        assert_eq!(Paper::named(name), None);
    }
}

#[test]
fn an_app_reads_the_size_from_the_name() {
    for (name, format) in [
        ("Letter", "custom_letter_215.9x279.4mm"),
        ("Env10", "custom_env10_104.775x241.3mm"),
        ("100x150mm", "custom_100x150mm_100x150mm"),
    ] {
        assert_eq!(Paper::named(name).unwrap().format(), format);
    }
}
