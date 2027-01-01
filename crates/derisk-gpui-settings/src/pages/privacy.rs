//! The Privacy page: the privacy display, devices, history, screenshots,
//! file search and trash. Flatpak apps are under them.

use derisk_words::t;
use gpui::{AnyElement, Context, Div, IntoElement, ParentElement, Styled, div};
use mcsapi_components_gpui::Measure;

use crate::{SettingsWindow, dial::Dial};

impl SettingsWindow {
    pub(super) fn privacy(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.app.settings.privacy;
        let rows = vec![
            self.privacy_display(cx),
            self.sensors(cx),
            self.row(
                t!("History"),
                Self::stack(vec![
                    Self::check(
                        cx,
                        "recent",
                        t!("Remember what was opened"),
                        p.remember_recent,
                        |s, v| s.privacy.remember_recent = v,
                    )
                    .into_any_element(),
                ]),
            ),
            self.row(
                t!("Screenshots"),
                Self::stack(vec![
                    Self::check(
                        cx,
                        "redact",
                        t!("Black out secrets"),
                        p.redact_screenshots,
                        |s, v| s.privacy.redact_screenshots = v,
                    )
                    .into_any_element(),
                ]),
            ),
            self.file_search(cx),
            self.row(
                t!("Trash"),
                self.dial(
                    cx,
                    Dial::new("trash", f32::from(p.empty_trash_days), 0.0, 365.0)
                        .suffix(t!("days"))
                        .zero(t!("Keep files")),
                    |s, v| s.privacy.empty_trash_days = Dial::whole(v),
                ),
            ),
        ];
        let apps = self.flatpak_apps(cx);
        div()
            .flex()
            .flex_col()
            .gap(Measure::space(24.0))
            .child(Self::rows(rows))
            .child(apps)
            .into_any_element()
    }

    fn sensors(&self, cx: &mut Context<Self>) -> Div {
        let p = self.app.settings.privacy.devices;
        self.row(
            t!("Allow"),
            Self::stack(vec![
                Self::check(
                    cx,
                    "location",
                    t!("Location services"),
                    p.location,
                    |s, v| {
                        s.privacy.devices.location = v;
                    },
                )
                .into_any_element(),
                Self::check(cx, "camera", t!("Camera"), p.camera, |s, v| {
                    s.privacy.devices.camera = v;
                })
                .into_any_element(),
                Self::check(cx, "mic", t!("Microphone"), p.microphone, |s, v| {
                    s.privacy.devices.microphone = v;
                })
                .into_any_element(),
            ]),
        )
    }
}
