//! The Privacy page: the privacy display, devices, history, screenshots,
//! file search, trash and Flatpak apps, each folded under its name.

use derisk_words::t;
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, px};
use mcsapi_components_gpui::{Collapsible, Switch};

use super::flatpak_group::Group;
use crate::{SettingsWindow, dial::Dial};

impl SettingsWindow {
    pub(super) fn privacy(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.app.settings.privacy;
        let recent = Self::check(
            cx,
            "recent",
            t!("Remember what was opened"),
            p.remember_recent,
            |s, v| s.privacy.remember_recent = v,
        );
        let redact = Self::check(
            cx,
            "redact",
            t!("Black out secrets"),
            p.redact_screenshots,
            |s, v| s.privacy.redact_screenshots = v,
        );
        let parts = vec![
            self.privacy_display(cx),
            self.sensors(cx),
            Self::category("history", t!("History"), p.remember_recent, recent),
            Self::category(
                "screenshots",
                t!("Screenshots"),
                p.redact_screenshots,
                redact,
            ),
            self.file_search(cx),
            self.trash(cx),
        ];
        let parts = parts.into_iter().map(IntoElement::into_any_element);
        let parts = parts.chain([self.flatpak_apps(cx)]).collect();
        Self::section(parts).gap(px(0.0)).into_any_element()
    }

    /// The category `name`, which says whether it is `on` and opens to
    /// what switches it.
    pub(super) fn category(
        id: &'static str,
        name: &'static str,
        on: bool,
        switch: Switch,
    ) -> Collapsible {
        Collapsible::new(id, name)
            .detail(if on { t!("On") } else { t!("Off") })
            .child(switch)
    }

    /// What apps may use, once for all of them.
    fn sensors(&self, cx: &mut Context<Self>) -> Collapsible {
        let p = self.app.settings.privacy.devices;
        let mut group = Group::new("every", t!("Allow"));
        let location = Self::check(
            cx,
            "location",
            t!("Location services"),
            p.location,
            |s, v| {
                s.privacy.devices.location = v;
            },
        );
        group.push(p.location, location.into_any_element());
        let camera = Self::check(cx, "camera", t!("Camera"), p.camera, |s, v| {
            s.privacy.devices.camera = v;
        });
        group.push(p.camera, camera.into_any_element());
        let microphone = Self::check(cx, "mic", t!("Microphone"), p.microphone, |s, v| {
            s.privacy.devices.microphone = v;
        });
        group.push(p.microphone, microphone.into_any_element());
        group.show()
    }

    /// How long the trash keeps files. The header says it, so the slider
    /// stands alone.
    fn trash(&self, cx: &mut Context<Self>) -> Collapsible {
        let days = f32::from(self.app.settings.privacy.empty_trash_days);
        let dial = Dial::new("trash", days, 0.0, 365.0)
            .suffix(t!("days"))
            .zero(t!("Keep files"));
        let (slider, says) = dial.into_parts(self.room.fit(260.0));
        let slider = slider.on_change(cx.listener(|this, value: &f32, _, cx| {
            this.app.settings.privacy.empty_trash_days = Dial::whole(*value);
            cx.notify();
        }));
        Collapsible::new("trash-kept", t!("Trash"))
            .detail(says)
            .child(gpui::div().flex().justify_end().child(slider))
    }
}
