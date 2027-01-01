//! Where the monitors are on the map.

use derisk_nearest::Nearest;

/// Where each monitor is drawn: as it stands, scaled down.
pub(super) struct Map {
    boxes: Vec<[f32; 4]>,
    scale: f32,
}

impl Map {
    pub(super) fn height() -> f32 {
        220.0
    }

    /// The monitors on a map `width` wide, each by its size and its area on
    /// the desktop. Those without a place of their own are in a row.
    pub(super) fn new(
        monitors: impl Iterator<Item = ((i32, i32), Option<[i32; 4]>)>,
        width: f32,
    ) -> Self {
        let mut areas: Vec<[i32; 4]> = Vec::new();
        let mut right = 0;
        for ((across, down), area) in monitors {
            let apart = if areas.is_empty() { 0 } else { across / 12 };
            let area = area.unwrap_or([right + apart, 0, across, down]);
            right = right.max(area[0] + area[2]);
            areas.push(area);
        }
        let bottom = areas.iter().map(|area| area[1] + area[3]).max();
        let across: f32 = right.max(1).nearest();
        let down: f32 = bottom.unwrap_or(1).max(1).nearest();
        // Around the monitors, which leaves room to drag one.
        let margin = 28.0;
        let height = Self::height();
        let scale = (across / (width - 2.0 * margin)).max(down / (height - 2.0 * margin));
        let left = (width - across / scale) / 2.0;
        let top = (height - down / scale) / 2.0;
        let boxes = areas.into_iter().map(|area| {
            let [from, above, wide, high] = area.map(|side| {
                let side: f32 = side.nearest();
                side / scale
            });
            [left + from, top + above, wide, high]
        });
        Self {
            boxes: boxes.collect(),
            scale,
        }
    }

    /// Left, top, width and height of each, in the order of the monitors.
    pub(super) fn boxes(&self) -> &[[f32; 4]] {
        &self.boxes
    }

    /// How many desktop pixels one of the map's is.
    pub(super) fn scale(&self) -> f32 {
        self.scale
    }
}

#[cfg(test)]
mod tests;
