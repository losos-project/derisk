//! The Power page.

use derisk_settings_model::LowPower;
use derisk_system_settings::profiles;
use gpui::{AnyElement, Context, Div};
use mcsapi_components_gpui::{Select, ToggleGroup};

use crate::{SettingsWindow, dial::Dial};

/// The power mode power-profiles-daemon has, read off the window's thread.
#[derive(Default)]
pub struct PowerModes {
    read: Modes,
    busy: bool,
    /// Why the last switch failed.
    error: Option<String>,
}

/// What the daemon said of its modes.
#[derive(Default)]
enum Modes {
    /// It was not asked yet.
    #[default]
    Unread,
    /// It is not there.
    NoDaemon,
    /// The modes there are, and the one it is in.
    Read(profiles::Profiles),
}

impl SettingsWindow {
    pub(super) fn power(&mut self, cx: &mut Context<Self>) -> AnyElement {
        if matches!(self.power_modes.read, Modes::Unread) && !self.power_modes.busy {
            self.switch_power_mode(None, cx);
        }
        let p = self.app.settings.power;
        let modes: Vec<(LowPower, &str)> = LowPower::ALL
            .into_iter()
            .map(|mode| (mode, mode.label()))
            .collect();
        let mut rows = vec![
            self.minutes(cx, "Dim screen after", p.dim_after_min, |s, v| {
                s.power.dim_after_min = Dial::whole(v);
            }),
            self.minutes(cx, "Lock after", p.lock_after_min, |s, v| {
                s.power.lock_after_min = Dial::whole(v);
            }),
            self.minutes(cx, "Suspend after", p.suspend_after_min, |s, v| {
                s.power.suspend_after_min = Dial::whole(v);
            }),
            self.row(
                "Low power mode",
                Self::choose(cx, "low-power", &modes, p.low_power, |s, mode| {
                    s.power.low_power = mode;
                }),
            ),
            self.note_row(
                cx,
                "Turns off blur, shadows and animations. Frames stay at 60 per second or more.",
            ),
            self.row(
                "Graphics card",
                Self::check(cx, "gpu", "Draw the desktop with it", p.gpu_rendering, |s, on| {
                    s.power.gpu_rendering = on;
                }),
            ),
            self.note_row(
                cx,
                "The processor draws by default, which leaves the graphics card free for virtual machines and games. Takes effect at your next sign-in.",
            ),
        ];
        // Without power-profiles-daemon there is nothing to choose, and the
        // row is left out rather than shown dead.
        if let Modes::Read((profiles, active)) = &self.power_modes.read {
            rows.push(self.power_mode_row(profiles, active.as_deref(), cx));
            if let Some(error) = &self.power_modes.error {
                let line = format!("Could not change the power mode: {error}");
                rows.push(self.row("", Self::failure(cx, line)));
            }
            rows.push(self.note_row(cx, "Applies at once, to the whole machine."));
        }
        Self::rows(rows)
    }

    /// A slider of minutes, where zero is never.
    fn minutes(
        &self,
        cx: &mut Context<Self>,
        label: &'static str,
        value: u16,
        apply: fn(&mut derisk_settings_model::Settings, f32),
    ) -> Div {
        let dial = Dial::new(label, f32::from(value), 0.0, 240.0)
            .suffix(" min")
            .zero("Never");
        self.row(label, self.dial(cx, dial, apply))
    }

    fn power_mode_row(
        &self,
        profiles: &[String],
        active: Option<&str>,
        cx: &mut Context<Self>,
    ) -> Div {
        let options: Vec<(String, &str)> = profiles
            .iter()
            .map(|name| (name.clone(), profiles::label(name)))
            .collect();
        let selected = active.and_then(|active| profiles.iter().position(|name| *name == active));
        let names = profiles.to_vec();
        let labels = options.iter().map(|(_, label)| (*label).to_owned());
        let free = !self.power_modes.busy;
        let switch = cx.listener(move |this, pick: &Option<usize>, _, cx| {
            if let Some(name) = pick.and_then(|index| names.get(index)) {
                this.switch_power_mode(Some(name.clone()), cx);
            }
        });
        // The three side by side are wider than a small window's control.
        if self.room.control < 304.0 {
            let list = Select::new("power-mode", labels, selected).enabled(free);
            return self.row("Power mode", list.on_change(switch));
        }
        let group = ToggleGroup::new("power-mode", labels, selected).enabled(free);
        self.row("Power mode", group.on_select(switch))
    }

    /// Reads the profiles, after switching to `set` if given, off the
    /// window's thread: `powerprofilesctl` is a program that takes a moment
    /// to start.
    fn switch_power_mode(&mut self, set: Option<String>, cx: &mut Context<Self>) {
        self.power_modes.busy = true;
        cx.spawn(async move |this, cx| {
            let (read, error) = cx
                .background_executor()
                .spawn(async move {
                    let set = set.map_or(Ok(()), |profile| profiles::set(&profile));
                    (profiles::read(), set.err())
                })
                .await;
            this.update(cx, |this, cx| {
                this.power_modes.read = read.map_or(Modes::NoDaemon, Modes::Read);
                this.power_modes.error = error;
                this.power_modes.busy = false;
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }
}
