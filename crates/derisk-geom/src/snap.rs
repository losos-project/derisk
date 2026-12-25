//! Windows-style snapping: edge/corner drop zones and Super+arrow nudging.

use mcsapi::Geometry;
use serde::{Deserialize, Serialize};

use crate::geom::{Point, gap_insets, inset_sides, rect};

/// A region of the work area that a window can be snapped into.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SnapZone {
    /// Left half.
    Left,
    /// Right half.
    Right,
    /// Top-left quarter.
    TopLeft,
    /// Top-right quarter.
    TopRight,
    /// Bottom-left quarter.
    BottomLeft,
    /// Bottom-right quarter.
    BottomRight,
    /// The whole work area.
    Maximize,
}

/// Arrow direction for keyboard snapping (Super+arrow).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    /// Left arrow.
    Left,
    /// Right arrow.
    Right,
    /// Up arrow.
    Up,
    /// Down arrow.
    Down,
}

/// The outcome of nudging a window with Super+arrow.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Nudge {
    /// Snap into the zone.
    Snap(SnapZone),
    /// Return to the free-floating restore geometry.
    Restore,
    /// Minimize the window.
    Minimize,
}

/// Distances, in logical pixels, that trigger snapping while dragging.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SnapConfig {
    /// How close the pointer must be to an edge.
    pub edge: i32,
    /// How far along an edge a corner (quarter) zone extends.
    pub corner: i32,
}

impl Default for SnapConfig {
    fn default() -> Self {
        Self {
            edge: 12,
            corner: 96,
        }
    }
}

impl SnapZone {
    /// The zone's frame inside `area`, separated from neighbours by `gap`.
    ///
    /// A maximized window has no neighbours to be separated from, so it
    /// takes the whole area rather than leaving a strip of wallpaper round it.
    #[must_use]
    pub fn geometry(self, area: Geometry, gap: i32) -> Geometry {
        let whole = area;
        let ((area_before, area_after), (tile_before, tile_after)) = gap_insets(gap);
        let area = inset_sides(area, area_before, area_after);
        let (x, y, w, h) = (area.loc.x, area.loc.y, area.size.w, area.size.h);
        let (lw, th) = (w / 2, h / 2);
        let raw = match self {
            Self::Left => rect(x, y, lw, h),
            Self::Right => rect(x + lw, y, w - lw, h),
            Self::TopLeft => rect(x, y, lw, th),
            Self::TopRight => rect(x + lw, y, w - lw, th),
            Self::BottomLeft => rect(x, y + th, lw, h - th),
            Self::BottomRight => rect(x + lw, y + th, w - lw, h - th),
            Self::Maximize => return whole,
        };
        inset_sides(raw, tile_before, tile_after)
    }

    /// The zone that "Snap Assist" offers to fill after snapping into `self`.
    #[must_use]
    pub fn complement(self) -> Option<Self> {
        match self {
            Self::Left => Some(Self::Right),
            Self::Right => Some(Self::Left),
            Self::TopLeft => Some(Self::TopRight),
            Self::TopRight => Some(Self::TopLeft),
            Self::BottomLeft => Some(Self::BottomRight),
            Self::BottomRight => Some(Self::BottomLeft),
            Self::Maximize => None,
        }
    }

    /// Windows' Super+arrow behaviour starting from `current` (`None` = floating/tiled).
    #[must_use]
    pub fn nudge(current: Option<Self>, direction: Direction) -> Nudge {
        use Nudge::{Minimize, Restore, Snap};
        use SnapZone::{BottomLeft, BottomRight, Left, Maximize, Right, TopLeft, TopRight};
        // Where left, right, up and down lead.
        let [left, right, up, down] = match current {
            None => [Snap(Left), Snap(Right), Snap(Maximize), Minimize],
            Some(Maximize) => [Snap(Left), Snap(Right), Snap(Maximize), Restore],
            Some(Left) => [Snap(Left), Restore, Snap(TopLeft), Snap(BottomLeft)],
            Some(Right) => [Restore, Snap(Right), Snap(TopRight), Snap(BottomRight)],
            Some(TopLeft) => [Snap(TopLeft), Snap(TopRight), Snap(Maximize), Snap(Left)],
            Some(TopRight) => [Snap(TopLeft), Snap(TopRight), Snap(Maximize), Snap(Right)],
            Some(BottomLeft) => [Snap(BottomLeft), Snap(BottomRight), Snap(Left), Minimize],
            Some(BottomRight) => [Snap(BottomLeft), Snap(BottomRight), Snap(Right), Minimize],
        };
        match direction {
            Direction::Left => left,
            Direction::Right => right,
            Direction::Up => up,
            Direction::Down => down,
        }
    }
}

/// The zone under a dragged pointer, if it touches an edge of `area`.
///
/// Like Windows: left/right edges snap halves, the top edge maximizes, and
/// the ends of each edge snap quarters. The bottom edge only snaps corners.
/// Points above the work area (e.g. over the top bar) count as the top edge.
#[must_use]
pub fn zone_at(point: Point, area: Geometry, config: SnapConfig) -> Option<SnapZone> {
    let (px, py) = point;
    let (left, top) = (area.loc.x, area.loc.y);
    let (right, bottom) = (left + area.size.w - 1, top + area.size.h - 1);
    let near_left = px <= left + config.edge;
    let near_right = px >= right - config.edge;
    let near_top = py <= top + config.edge;
    let near_bottom = py >= bottom - config.edge;
    let top_end = py <= top + config.corner;
    let bottom_end = py >= bottom - config.corner;
    let left_end = px <= left + config.corner;
    let right_end = px >= right - config.corner;

    if near_left {
        Some(if top_end {
            SnapZone::TopLeft
        } else if bottom_end {
            SnapZone::BottomLeft
        } else {
            SnapZone::Left
        })
    } else if near_right {
        Some(if top_end {
            SnapZone::TopRight
        } else if bottom_end {
            SnapZone::BottomRight
        } else {
            SnapZone::Right
        })
    } else if near_top {
        Some(if left_end {
            SnapZone::TopLeft
        } else if right_end {
            SnapZone::TopRight
        } else {
            SnapZone::Maximize
        })
    } else if near_bottom && left_end {
        Some(SnapZone::BottomLeft)
    } else if near_bottom && right_end {
        Some(SnapZone::BottomRight)
    } else {
        None
    }
}
