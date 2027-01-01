//! Drawing a frame, and whether one is needed.

use std::{collections::HashMap, time::Duration};

use derisk_geom::geom::inset;
use derisk_shell::{overview::Battery, privacy_display::Area as CoverArea, window_motion::Shown};
use derisk_shell_ui::{
    ui::to_rect,
    wallpaper::{self, Visibility},
};
use derisk_time::Clock;
use mcsapi::WindowId;
use mcsapi_compositor::{
    self as compositor, Blur, OutputTiming, Placement,
    canvas::{Canvas, Painter, Rect},
};

use super::session::Session;

/// What the chrome shows of the state [`Session`]'s tick reads, so a
/// frame is drawn when it changes and not otherwise.
#[derive(PartialEq)]
pub(super) struct Polled {
    pub(super) clock: Clock,
    pub(super) battery: Option<Battery>,
    pub(super) failed_units: Vec<String>,
    pub(super) machines: derisk_shell::bar::Machines,
    pub(super) can_hibernate: bool,
    pub(super) dimmed: bool,
    pub(super) locked: bool,
    pub(super) cover: Option<CoverArea>,
    /// Where each window is drawn: it changes every frame a window moves.
    pub(super) shown: HashMap<WindowId, Shown>,
    /// The cards showing, and how many notifications there are at all.
    pub(super) notifications: (Vec<u32>, usize),
}

impl Session {
    /// The chrome asks the canvas for the frames its own motion needs; this adds
    /// the ones for what the tick polled, so a still desktop draws once a
    /// minute for the clock rather than every refresh.
    pub(super) fn needs_frame(&mut self) -> bool {
        let stack = self.notifications.stack();
        let do_not_disturb = self.settings.current().notifications.do_not_disturb;
        let polled = Polled {
            clock: self.shell.clock,
            battery: self.shell.battery,
            failed_units: self.shell.failed_units.clone(),
            machines: self.shell.machines.clone(),
            can_hibernate: self.shell.can.hibernate,
            dimmed: self.shell.dimmed,
            locked: self.lock.is_locked(),
            cover: self.shell.privacy_cover,
            shown: self.shown.clone(),
            notifications: (
                stack.shown(do_not_disturb).map(|n| n.id).collect(),
                stack.len(),
            ),
        };
        let changed = self.polled.as_ref() != Some(&polled);
        self.polled = Some(polled);
        std::mem::take(&mut self.redraw) || changed
    }

    /// The wallpaper on every monitor, and in between nothing.
    pub(super) fn paint_background(&mut self, painter: &Painter) {
        let look = self.shell.look();
        let gap = self.shell.profile().gap;
        let windows = self.shell.placements();
        let mut areas = self.shell.monitors().map(|area| {
            let windows = windows.iter().map(|p| p.frame);
            wallpaper::covered(inset(self.shell.work_area_in(area), gap), windows)
        });
        let screens: Vec<Rect> = self.shell.monitors().map(to_rect).collect();
        let seen = Visibility {
            // Tiled windows leave gaps between them; strips that thin aren't
            // worth decoding video for.
            covered: !self.shell.overview_visible() && areas.all(|covered| covered),
            low_power: look.low_power,
            reduce_motion: !look.animate,
        };
        drop(areas);
        let buttons = self.shell.dock().map(|dock| to_rect(dock.area()));
        self.wallpaper.stay_clear_of(buttons);
        self.wallpaper
            .paint(painter, &screens, &self.ui.theme, seen);
    }

    pub(super) fn paint_decoration(&mut self, painter: &Painter, placement: &Placement) {
        if let Some(p) = self
            .shell
            .placements()
            .into_iter()
            .find(|p| p.window == placement.window)
        {
            self.ui.paint_decoration(painter, &self.shell, &p);
        }
    }

    pub(super) fn chrome(&mut self, canvas: &Canvas, elapsed_ms: u32) {
        if self.lock.is_locked() {
            return;
        }
        self.ui.begin(canvas, &self.shell);
        self.stage_chrome(canvas);
        self.ui.show(canvas, &self.shell, elapsed_ms);
        self.widgets_chrome(canvas);
        self.bar_chrome(canvas);
        self.palette_chrome(canvas);
        self.dock_chrome(canvas);
        self.guide_chrome(canvas);
        self.cards_chrome(canvas);
        self.sheet_chrome(canvas);
        self.cover_chrome(canvas);
        self.osk_chrome(canvas);
        self.osd_chrome(canvas);
        self.ui.show_last(canvas, &self.shell);
        self.palette_opened();
    }

    pub(super) fn blur_regions(&self) -> Vec<Blur> {
        if self.lock.is_locked() {
            return Vec::new();
        }
        self.ui
            .blur_regions()
            .iter()
            .map(|b| Blur {
                area: b.area,
                corner_radius: b.corner_radius,
                strength: b.strength,
            })
            .collect()
    }

    pub(super) fn frame_interval(&self, timing: OutputTiming) -> Duration {
        let look = self.shell.look();
        let timing = OutputTiming {
            vrr: look.vrr.unwrap_or(timing.vrr),
            ..timing
        };
        match look.min_fps {
            Some(fps) => timing.interval_at_least(fps),
            None => timing.refresh_interval(),
        }
    }

    pub(super) fn startup_done(&self) -> bool {
        self.ui.startup_done()
    }

    pub(super) fn gpui_pictures(&mut self, pictures: &compositor::GpuiPictures) {
        self.bar_pictures(pictures);
        self.keep_overlays(pictures);
    }

    pub(super) fn wants_window_pictures(&self) -> bool {
        // The overview's cards show what each window holds.
        self.shell.overview_visible() && !self.lock.is_locked()
    }
}
