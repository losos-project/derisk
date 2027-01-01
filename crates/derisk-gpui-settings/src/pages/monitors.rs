//! The monitors at the top of the Desktop page: the map they are moved on,
//! and what the one picked there shows.

use derisk_nearest::Nearest;
use derisk_settings::monitors::{Change, Monitor};
use derisk_settings_model::ScreenMode;
use derisk_words::t;
use gpui::{
    AnyElement, App, Context, Div, IntoElement, ParentElement as _, Styled as _, Window, div,
};
use mcsapi_components_gpui::{Measure, Select, Switch};

use crate::SettingsWindow;

impl SettingsWindow {
    /// The map and the rows of the monitor picked on it; nothing until the
    /// session said which there are.
    pub(super) fn monitors(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let monitor = self.screens.ui().chosen()?.clone();
        let several = self.screens.ui().monitors().len() > 1;
        let mirrored = self.screens.ui().layout().mirrored();
        let mut parts = vec![self.map(cx).into_any_element()];
        let mut rows = Vec::new();
        if monitor.area().is_some() {
            let size = Self::resolution(&monitor, cx);
            let rate = Self::refresh_rate(&monitor, cx);
            let both = div().flex().flex_wrap().gap(Measure::space(8.0));
            rows.push(self.row(t!("Resolution"), both.child(size).children(rate)));
        }
        if several {
            rows.push(self.part(&monitor, cx));
            let mirror = Switch::new("mirror", mirrored)
                .label(t!("Same picture on all"))
                .on_change(Self::laying_out(cx, |this, on: &bool| {
                    Some(this.screens.ui().mirror(*on))
                }));
            rows.push(self.row(t!("Mirroring"), mirror));
        }
        parts.push(Self::rows(rows));
        Some(
            Self::section(parts)
                .gap(Measure::space(18.0))
                .into_any_element(),
        )
    }

    /// Does what `change` says with a control's value.
    fn laying_out<T: 'static>(
        cx: &mut Context<Self>,
        change: impl Fn(&Self, &T) -> Option<Change> + 'static,
    ) -> impl Fn(&T, &mut Window, &mut App) + 'static {
        cx.listener(move |this, value: &T, _, cx| {
            if let Some(change) = change(this, value) {
                this.ask_monitors(Some(change), cx);
            }
        })
    }

    /// The resolutions the monitor says it has, the largest first. Another
    /// one comes at the rate nearest to the one in use.
    fn resolution(monitor: &Monitor, cx: &mut Context<Self>) -> Select {
        let mut sizes: Vec<_> = monitor.modes().iter().map(|mode| mode.size()).collect();
        sizes.sort_by_key(|(across, down)| (-across, -down));
        sizes.dedup();
        let now = sizes.iter().position(|s| *s == monitor.mode().size());
        let options: Vec<_> = sizes.iter().map(|(w, h)| format!("{w} × {h}")).collect();
        let monitor = monitor.clone();
        Select::new("resolution", options, now)
            .label(t!("Resolution"))
            .on_change(Self::laying_out(cx, move |this, pick: &Option<usize>| {
                let wanted = sizes
                    .get((*pick)?)
                    .filter(|s| **s != monitor.mode().size())?;
                let modes = monitor.modes().iter().filter(|mode| mode.size() == *wanted);
                let rate = monitor.mode().refresh_mhz();
                let mode = modes.min_by_key(|mode| mode.refresh_mhz().abs_diff(rate))?;
                Some(this.screens.ui().show(monitor.name(), *mode))
            }))
    }

    /// The refresh rates it has at this resolution, where it has several.
    fn refresh_rate(monitor: &Monitor, cx: &mut Context<Self>) -> Option<Select> {
        let now = monitor.mode();
        let same = |mode: &&ScreenMode| mode.size() == now.size();
        let mut modes: Vec<_> = monitor.modes().iter().filter(same).copied().collect();
        modes.sort_by_key(|mode| std::cmp::Reverse(mode.refresh_mhz()));
        modes.dedup();
        if modes.len() < 2 {
            return None;
        }
        let options: Vec<_> = modes.iter().map(Self::rate).collect();
        let selected = modes.iter().position(|mode| *mode == now);
        let name = monitor.name().to_owned();
        let select = Select::new("refresh-rate", options, selected)
            .label(t!("Refresh rate"))
            .on_change(Self::laying_out(cx, move |this, pick: &Option<usize>| {
                let mode = modes.get((*pick)?).filter(|mode| **mode != now)?;
                Some(this.screens.ui().show(&name, *mode))
            }));
        Some(select)
    }

    fn rate(mode: &ScreenMode) -> String {
        let hundredths: f32 = (mode.refresh_mhz() / 10).nearest();
        format!("{} Hz", hundredths / 100.0)
    }

    /// What the monitor is for, among several.
    fn part(&self, monitor: &Monitor, cx: &mut Context<Self>) -> Div {
        let monitors = self.screens.ui().monitors();
        let main = monitors.first().is_some_and(|m| m.name() == monitor.name());
        let on = monitor.area().is_some();
        let last = on && monitors.iter().filter(|m| m.area().is_some()).count() < 2;
        let (name, same) = (monitor.name().to_owned(), monitor.name().to_owned());
        let use_it = Switch::new("monitor-on", on)
            .label(t!("Use it"))
            .enabled(!last)
            .on_change(Self::laying_out(cx, move |this, on: &bool| {
                Some(this.screens.ui().turn(&name, *on))
            }));
        let main = Switch::new("monitor-main", main && on)
            .label(t!("Main one"))
            .enabled(on && !main)
            .on_change(Self::laying_out(cx, move |this, on: &bool| {
                on.then(|| this.screens.ui().make_main(&same))
            }));
        let both = div()
            .flex()
            .flex_col()
            .items_start()
            .gap(Measure::space(10.0));
        self.row(t!("Monitor"), both.child(use_it).child(main))
    }
}
