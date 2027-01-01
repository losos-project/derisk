//! The overview screen: workspace strip, window grid and widget column.

mod grip;
mod tile;

use std::path::Path;

use mcsapi::Geometry;
use serde::{Deserialize, Serialize};

use derisk_geom::geom::{centered, inset, rect};
use derisk_nearest::Nearest;

// The overview's widgets used to be a fixed enum drawn here (Clock,
// Calendar, Battery, Suggestions, Notes, Units). Each is now a widget plugin
// under plugins/widgets/, so the board is whatever plugins are loaded; see
// `crate::widgets`.

pub use grip::{Act, Grip};
pub use tile::{Target, Tile};

/// Regions of the overview.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OverviewLayout {
    /// Workspace thumbnails.
    pub workspaces: Geometry,
    /// Window grid.
    pub windows: Geometry,
    /// Widget column.
    pub widgets: Geometry,
}

impl OverviewLayout {
    /// Splits `area`.
    #[must_use]
    pub fn new(area: Geometry) -> Self {
        if area.size.w < Self::least_width() {
            return Self::stacked(inset(area, 12));
        }
        let area = inset(area, 16);
        let (x, y, w, h) = (area.loc.x, area.loc.y, area.size.w, area.size.h);
        let widgets_w = 320.min(w / 3);
        let strip = 110.min(h / 6);
        let main_w = w - widgets_w - 16;
        Self {
            workspaces: rect(x, y, main_w, strip),
            windows: rect(x, y + strip + 16, main_w, (h - strip - 16).max(1)),
            widgets: rect(x + main_w + 16, y, widgets_w, h),
        }
    }

    /// Below this width the widgets have no room beside the windows.
    const fn least_width() -> i32 {
        600
    }

    /// A narrow `area`: the workspaces over the windows, and the widgets under
    /// both.
    fn stacked(area: Geometry) -> Self {
        let (x, y, w, h) = (area.loc.x, area.loc.y, area.size.w, area.size.h);
        let (strip, gap) = (72.min(h / 6), 12);
        let windows = (h * 2 / 5).max(1);
        let under = y + strip + gap + windows + gap;
        Self {
            workspaces: rect(x, y, w, strip),
            windows: rect(x, y + strip + gap, w, windows),
            widgets: rect(x, under, w, (y + h - under).max(1)),
        }
    }
}

/// `count` equal cells side by side across `area` (the workspace strip).
#[must_use]
pub fn row(count: usize, area: Geometry, gap: i32) -> Vec<Geometry> {
    if count == 0 {
        return Vec::new();
    }
    let cells: i32 = count.nearest();
    let w = ((area.size.w - gap * (cells - 1)) / cells).max(1);
    (0..cells)
        .map(|i| rect(area.loc.x + i * (w + gap), area.loc.y, w, area.size.h))
        .collect()
}

/// Grid cells for `count` windows inside `area`, filled row by row.
///
/// Columns are chosen so cells stay close to the area's aspect ratio.
pub fn grid(count: usize, area: Geometry, gap: i32) -> impl Iterator<Item = Geometry> {
    let aspect = f64::from(area.size.w) / f64::from(area.size.h.max(1));
    // No windows is laid out as one, so nothing divides by zero; the range
    // below still yields no cells.
    let shown = count.max(1);
    let across: f64 = shown.nearest();
    let cols: usize = (across * aspect).sqrt().ceil().nearest();
    let cols = cols.clamp(1, shown);
    let rows = shown.div_ceil(cols);
    let last_row = shown - (rows - 1) * cols;
    let side = |length: i32, cells: usize| {
        let cells: i32 = cells.nearest();
        (length - gap * (cells - 1)) / cells
    };
    let (width, height) = (side(area.size.w, cols), side(area.size.h, rows));
    (0..count).map(move |i| {
        let (row, col) = (i / cols, i % cols);
        // Center a short last row.
        let in_row = if row + 1 == rows { last_row } else { cols };
        let [row, col, missing]: [i32; 3] = [row, col, cols - in_row].map(Nearest::nearest);
        rect(
            area.loc.x + missing * (width + gap) / 2 + col * (width + gap),
            area.loc.y + row * (height + gap),
            width.max(1),
            height.max(1),
        )
    })
}

/// Scales a window frame to fit a cell, preserving its aspect ratio.
#[must_use]
pub fn fit(window: Geometry, cell: Geometry) -> Geometry {
    let scale = (f64::from(cell.size.w) / f64::from(window.size.w.max(1)))
        .min(f64::from(cell.size.h) / f64::from(window.size.h.max(1)))
        .min(1.0);
    let scaled = |side: i32| (f64::from(side) * scale).nearest();
    centered(cell, scaled(window.size.w), scaled(window.size.h))
}

/// Where `frame`, a window on a screen whose work area is `area`, sits in
/// `screen`, that work area drawn in miniature (from [`fit`]): the
/// overview's workspace cells show their windows where they really are.
#[must_use]
pub fn miniature(frame: Geometry, area: Geometry, screen: Geometry) -> Geometry {
    let sx = f64::from(screen.size.w) / f64::from(area.size.w.max(1));
    let sy = f64::from(screen.size.h) / f64::from(area.size.h.max(1));
    let scaled = |length: i32, by: f64| -> i32 { (f64::from(length) * by).round().nearest() };
    let x = |v: i32| screen.loc.x + scaled(v - area.loc.x, sx);
    let y = |v: i32| screen.loc.y + scaled(v - area.loc.y, sy);
    let (x0, y0) = (x(frame.loc.x), y(frame.loc.y));
    let (x1, y1) = (x(frame.loc.x + frame.size.w), y(frame.loc.y + frame.size.h));
    rect(x0, y0, (x1 - x0).max(1), (y1 - y0).max(1))
}

/// Battery state for the battery widget.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Battery {
    /// Charge, 0–100.
    pub percent: u8,
    /// Whether it is charging.
    pub charging: bool,
    /// Whether the device runs on this battery. A full or "not charging"
    /// battery on external power is neither charging nor discharging.
    #[serde(default)]
    pub discharging: bool,
}

impl Battery {
    /// Reads the first battery under a `/sys/class/power_supply`-like directory.
    pub fn read(power_supply: &Path) -> Option<Self> {
        let mut entries: Vec<_> = std::fs::read_dir(power_supply)
            .ok()?
            .filter_map(Result::ok)
            .map(|e| e.path())
            .collect();
        entries.sort();
        let read = |dir: &Path, name: &str| std::fs::read_to_string(dir.join(name)).ok();
        let external_power = entries.iter().any(|dir| {
            read(dir, "type").is_some_and(|kind| kind.trim() != "Battery")
                && read(dir, "online").is_some_and(|online| online.trim() == "1")
        });
        entries.iter().find_map(|dir| {
            if read(dir, "type")?.trim() != "Battery" {
                return None;
            }
            let percent = read(dir, "capacity")?.trim().parse::<u8>().ok()?.min(100);
            let status = read(dir, "status").unwrap_or_default();
            let status = status.trim();
            Some(Self {
                percent,
                charging: matches!(status, "Charging" | "Full"),
                discharging: status == "Discharging" && !external_power,
            })
        })
    }
}
