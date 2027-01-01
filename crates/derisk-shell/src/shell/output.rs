//! The output, and the parts of it the bar and the windows get.

use std::collections::{BTreeMap, BTreeSet};

use derisk_settings_model::BarPosition;
use mcsapi::{Desktop, Geometry, WorkspaceId};

use super::{
    Shell,
    monitors::{Monitor, Showing},
    pointer::Press,
    trust::InputSource,
    workspaces::MAX_WORKSPACES,
};
use crate::{
    adaptive::{Habits, Profile},
    effects::{Effects, Look},
    indicators::Indicators,
    palette::Can,
    widgets::CustomWidgets,
};
use derisk_actions::{conversation::Conversation, menu::GlobalMenu, tray::Tray};
use derisk_desktop::apps::Apps;
use derisk_geom::geom::rect;
use derisk_time::Clock;

impl Shell {
    /// Creates a shell for an output with one open workspace.
    ///
    /// # Panics
    /// If mcsapi refuses the workspace IDs, which are always 1 to 9.
    pub fn new(output: Geometry, touch: bool) -> Self {
        let desktop = Desktop::new((1..=MAX_WORKSPACES).filter_map(WorkspaceId::new))
            .expect("workspace IDs are unique and nonzero");
        let first = desktop.active().id();
        let mut shell = Self {
            desktop,
            open: vec![first],
            windows: BTreeMap::new(),
            stack: Vec::new(),
            next_id: 1,
            monitors: vec![Showing::new(Monitor::new("", output), first)],
            last_shown: BTreeMap::new(),
            placed: BTreeMap::from([(first, output)]),
            profile: Profile::detect(output.size.w, output.size.h, touch),
            drag: None,
            press: Press::GoesToApp,
            overlays: BTreeSet::new(),
            desktop_shown: Vec::new(),
            gaps: None,
            snap_assist: None,
            pending: Vec::new(),
            conversation: Conversation::default(),
            model: None,
            model_running: None,
            menus: GlobalMenu::default(),
            tray: Tray::default(),
            widgets: CustomWidgets::default(),
            palette_sources: crate::palette::Sources::default(),
            habits: Habits::default(),
            clock: Clock::default(),
            battery: None,
            failed_units: Vec::new(),
            machines: crate::bar::Machines::default(),
            notch: 0.0,
            can: Can::default(),
            effects: Effects::default(),
            latest_input: InputSource::Person,
            agent_depth: 0,
            confirmation: None,
            apps: Apps::default(),
            dimmed: false,
            privacy_cover: None,
            kept_awake: false,
            indicators: Indicators::default(),
            external_bar: false,
        };
        shell.apply_profile_layout();
        shell
    }

    /// The effects in force now, from [`Shell::effects`] and the battery.
    #[must_use]
    pub fn look(&self) -> Look {
        self.effects.resolve(self.battery)
    }

    /// Updates the output (resolution change, rotation, dock/undock) where
    /// there is one monitor.
    pub fn set_output(&mut self, output: Geometry, touch: bool) {
        let same = Monitor::new(self.monitors[0].monitor().name(), output);
        self.set_monitors(vec![same], touch);
    }

    /// Takes the measures that suit the main monitor.
    pub(super) fn adapt(&mut self, output: Geometry, touch: bool) {
        let before = self.profile.form_factor;
        self.profile = Profile::detect(output.size.w, output.size.h, touch);
        self.apply_gaps();
        if before != self.profile.form_factor {
            self.apply_profile_layout();
        }
    }

    /// Sets the gap between tiled windows, in logical pixels: Settings'
    /// `desktop.gaps`. Windows move to it on the next frame.
    pub fn set_gaps(&mut self, gaps: u8) {
        self.gaps = Some(i32::from(gaps));
        self.apply_gaps();
    }

    fn apply_gaps(&mut self) {
        if let Some(gaps) = self.gaps {
            self.profile.gap = gaps;
        }
    }

    fn apply_profile_layout(&mut self) {
        let active = self.desktop.active().id();
        let ids: Vec<WorkspaceId> = self
            .desktop
            .workspaces()
            .map(mcsapi::Workspace::id)
            .collect();
        for id in ids {
            self.desktop.switch_to(id).expect("existing workspace");
            self.desktop.set_layout(self.profile.layout);
        }
        self.desktop.switch_to(active).expect("existing workspace");
    }

    /// The adaptive metrics in use.
    #[must_use]
    pub fn profile(&self) -> &Profile {
        &self.profile
    }

    /// What the main monitor shows: the whole screen when there is one.
    #[must_use]
    pub fn output(&self) -> Geometry {
        self.monitors[0].area()
    }

    /// Where the top bar is drawn, on the main monitor: along the top or
    /// bottom edge, as set in [`Effects::top_bar`]. An auto-hidden bar is
    /// drawn here while revealed.
    #[must_use]
    pub fn bar_area(&self) -> Geometry {
        let o = self.output();
        let bar = self.profile.top_bar.min(o.size.h - 1);
        match self.effects.top_bar.position {
            BarPosition::Top => rect(o.loc.x, o.loc.y, o.size.w, bar),
            BarPosition::Bottom => rect(o.loc.x, o.loc.y + o.size.h - bar, o.size.w, bar),
        }
    }

    /// What the windows on the monitor in use have to themselves.
    #[must_use]
    pub fn work_area(&self) -> Geometry {
        self.work_area_in(self.monitor_in_use())
    }

    /// The main monitor minus the top bar.
    #[must_use]
    pub fn main_work_area(&self) -> Geometry {
        self.work_area_in(self.output())
    }

    /// A monitor's area minus the top bar, where that is on it. An
    /// auto-hidden bar slides over windows instead of taking room from them.
    /// The on-screen keyboard takes no room here: it floats over windows
    /// (see [`Shell::keyboard_area`]).
    #[must_use]
    pub fn work_area_in(&self, whole: Geometry) -> Geometry {
        if whole != self.output() || self.effects.top_bar.autohide || self.external_bar {
            return whole;
        }
        let bar = self.bar_area().size.h;
        let y = match self.effects.top_bar.position {
            BarPosition::Top => whole.loc.y + bar,
            BarPosition::Bottom => whole.loc.y,
        };
        rect(whole.loc.x, y, whole.size.w, whole.size.h - bar)
    }
}
