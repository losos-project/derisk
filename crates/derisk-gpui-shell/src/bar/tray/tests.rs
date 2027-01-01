//! The pictures follow the tray, the indicators and the bar's colour.

use super::*;

/// The colour the item's picture is drawn in, blue first.
fn drawn(icons: &Icons) -> Vec<u8> {
    icons.get("chat").unwrap().as_bytes(0).unwrap().to_vec()
}

#[test]
fn the_icons_follow_the_bars_colour() {
    let mut icons = Icons::default();
    let item = |id: &str, icon| TrayIcon {
        id: id.into(),
        icon,
        ..TrayIcon::default()
    };
    let red = Pixels::from_rgba(1, 1, vec![220, 30, 30, 255]).unwrap();
    let items = [item("chat", red), item("none", Pixels::default())];
    icons.replace(1, &items);
    icons.draw(Color::rgb(1, 2, 3), &[]);
    assert_eq!(drawn(&icons), [3, 2, 1, 255]);
    assert!(icons.get("none").is_none());
    icons.draw(Color::BLACK, &[]);
    assert_eq!(drawn(&icons), [0, 0, 0, 255]);
    assert_eq!(icons.old.len(), 1);
}

#[test]
fn only_what_changed_is_drawn_again() {
    let item = |id: &str, red| TrayIcon {
        id: id.into(),
        icon: Pixels::from_rgba(1, 1, vec![red, 0, 0, 255]).unwrap(),
        ..TrayIcon::default()
    };
    let mut icons = Icons::default();
    icons.replace(1, &[item("chat", 1), item("sync", 1)]);
    icons.draw(Color::WHITE, &[]);
    let before = icons.get("chat").unwrap();
    icons.replace(2, &[item("chat", 1), item("sync", 2)]);
    assert!(Arc::ptr_eq(&before, &icons.get("chat").unwrap()));
    assert!(icons.get("sync").is_none());
    assert_eq!(icons.old.len(), 1);
}

#[test]
fn an_indicator_has_the_picture_of_its_state_alone() {
    let mut told = derisk_bar::Indicator {
        id: "down".into(),
        label: "Downloading".into(),
        svg: r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 1"><path d="M0 0h{percent}v1H0z"/></svg>"#.into(),
        percent: Some(50),
        opens: None,
    };
    let mut icons = Icons::default();
    icons.draw(Color::WHITE, &[Chip::Indicator(told.clone())]);
    let half = icons.get(&told.drawing()).unwrap();
    let drawn = half.as_bytes(0).unwrap().as_chunks::<4>().0.iter();
    assert_eq!(drawn.filter(|pixel| pixel[3] > 0).count(), 24);
    let before = told.drawing();
    told.percent = Some(100);
    icons.draw(Color::WHITE, &[Chip::Indicator(told.clone())]);
    assert!(icons.get(&before).is_none());
    assert!(icons.get(&told.drawing()).is_some());
    icons.draw(Color::WHITE, &[]);
    assert!(icons.pictures.is_empty());
}
