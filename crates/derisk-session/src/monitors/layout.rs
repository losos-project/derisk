//! What was chosen for the monitors, and what it comes to for those that
//! are connected.

use derisk_settings_model::{MonitorUse, Monitors as Prefs, ScreenMode};
use mcsapi::Geometry;
use mcsapi_compositor::{DisplayChoice, DisplayLayout, DisplayMode};
use serde_json::{Value, json};

use super::{Monitors, naming::Names};

impl Monitors {
    /// A mode as the compositor has it.
    fn shown(mode: ScreenMode) -> DisplayMode {
        DisplayMode::new(mode.size(), mode.refresh_mhz())
    }

    /// A mode as the settings have it.
    fn kept(mode: DisplayMode) -> ScreenMode {
        ScreenMode::new(mode.size(), mode.refresh_mhz())
    }

    /// What `prefs` comes to for the monitors that are connected.
    pub(super) fn layout(&self, prefs: &Prefs) -> DisplayLayout {
        let names = Names::of(&self.displays);
        let mut sorted: Vec<_> = self.displays.iter().zip(names.iter()).collect();
        // Where nobody chose, the computer's own screen is the main one.
        sorted.sort_by_key(|(display, name)| {
            let main = prefs.get(name).used() == MonitorUse::Main;
            (!main, !display.is_built_in(), display.connector())
        });
        let displays = sorted.into_iter().map(|(display, name)| {
            let known = prefs.get(name);
            DisplayChoice::new(display.connector())
                .mode(known.mode().map(Self::shown))
                .at(known.place())
                .off(known.used() == MonitorUse::Off)
        });
        DisplayLayout::new(prefs.mirrored(), displays.collect())
    }

    /// Puts the monitor `moved` beside the one it was dropped nearest to.
    pub(super) fn drop_beside(&self, prefs: &mut Prefs, moved: &str) {
        let names = Names::of(&self.displays);
        let mut wanted = None;
        let mut others = Vec::new();
        for (display, name) in self.displays.iter().zip(names.iter()) {
            let known = prefs.get(name);
            let on = known.used() != MonitorUse::Off;
            let Some(at) = known.place().filter(|_| on) else {
                continue;
            };
            let mode = display.mode_for(known.mode().map(Self::shown));
            let area = Geometry::new(at.into(), mode.size().into());
            if name == moved {
                wanted = Some((known, area));
            } else {
                others.push(area);
            }
        }
        if let Some((known, area)) = wanted {
            let corner = DisplayLayout::beside(area, &others).loc;
            prefs.put(known.placed(Some((corner.x, corner.y))));
        }
    }

    /// The monitors as `prefs` has them, and `prefs` with where each of
    /// them went.
    pub(super) fn describe(&self, mut prefs: Prefs) -> (Prefs, Value) {
        let arranged = self.layout(&prefs).arrange(self.displays.clone());
        let names = Names::of(&arranged);
        let mut monitors = Vec::new();
        for (display, name) in arranged.iter().zip(names.iter()) {
            let first = monitors.is_empty();
            let known = prefs.get(name);
            let used = match display.area() {
                // Alone it is the main one without anybody choosing that.
                _ if arranged.len() == 1 => known.used(),
                None => MonitorUse::Off,
                Some(_) if first => MonitorUse::Main,
                Some(_) => MonitorUse::On,
            };
            // Where it was before they all showed the same is where it is
            // afterwards.
            let area = display.area();
            let place = area.filter(|_| !prefs.mirrored());
            let place = place.map(|area| (area.loc.x, area.loc.y));
            let place = place.or(known.place());
            let mode = Self::kept(display.mode());
            let chosen = known.mode().map(|_| mode);
            prefs.put(known.showing(chosen).placed(place).used_as(used));
            let modes = display.modes().iter();
            let modes = modes.map(|mode| Self::kept(*mode).to_string());
            monitors.push(json!({
                "name": name,
                "label": Names::label(display, &arranged),
                "modes": modes.collect::<Vec<_>>(),
                "mode": mode.to_string(),
                "area": area.map(|a| [a.loc.x, a.loc.y, a.size.w, a.size.h]),
            }));
        }
        let settings = prefs.to_text();
        (prefs, json!({"settings": settings, "monitors": monitors}))
    }
}
