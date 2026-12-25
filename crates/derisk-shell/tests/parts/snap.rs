//! Snap zones, by pointer and by arrow key.

use derisk_geom::{
    geom::rect,
    snap::{Direction, Nudge, SnapConfig, SnapZone, zone_at},
};

#[test]
fn snap_zones_follow_windows_conventions() {
    let area = rect(0, 28, 1920, 1052);
    let cfg = SnapConfig::default();
    assert_eq!(zone_at((0, 500), area, cfg), Some(SnapZone::Left));
    assert_eq!(zone_at((1919, 500), area, cfg), Some(SnapZone::Right));
    assert_eq!(zone_at((900, 28), area, cfg), Some(SnapZone::Maximize));
    assert_eq!(zone_at((900, 5), area, cfg), Some(SnapZone::Maximize));
    assert_eq!(zone_at((2, 40), area, cfg), Some(SnapZone::TopLeft));
    assert_eq!(
        zone_at((1918, 1078), area, cfg),
        Some(SnapZone::BottomRight)
    );
    assert_eq!(zone_at((900, 1079), area, cfg), None);
    assert_eq!(zone_at((900, 500), area, cfg), None);

    let left = SnapZone::Left.geometry(area, 0);
    assert_eq!((left.loc.x, left.size.w, left.size.h), (0, 960, 1052));
    assert_eq!(SnapZone::Left.complement(), Some(SnapZone::Right));
}

#[test]
fn super_arrow_nudges_like_windows() {
    assert_eq!(
        SnapZone::nudge(None, Direction::Left),
        Nudge::Snap(SnapZone::Left)
    );
    assert_eq!(
        SnapZone::nudge(Some(SnapZone::Left), Direction::Up),
        Nudge::Snap(SnapZone::TopLeft)
    );
    assert_eq!(
        SnapZone::nudge(Some(SnapZone::Left), Direction::Right),
        Nudge::Restore
    );
    assert_eq!(
        SnapZone::nudge(None, Direction::Up),
        Nudge::Snap(SnapZone::Maximize)
    );
    assert_eq!(SnapZone::nudge(None, Direction::Down), Nudge::Minimize);
}
