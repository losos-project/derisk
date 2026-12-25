//! The Privacy page: the privacy display, devices, history, screenshots,
//! file search and trash. Flatpak apps are under them.

use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div, px};

use crate::{SettingsWindow, dial::Dial};

impl SettingsWindow {
    pub(super) fn privacy(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.app.settings.privacy;
        let rows = vec![
            self.privacy_display(cx),
            self.row(
                "Devices",
                Self::stack(vec![
                    Self::check(
                        cx,
                        "location",
                        "Location services",
                        p.devices.location,
                        |s, v| {
                            s.privacy.devices.location = v;
                        },
                    )
                    .into_any_element(),
                    Self::check(cx, "camera", "Camera", p.devices.camera, |s, v| {
                        s.privacy.devices.camera = v
                    })
                    .into_any_element(),
                    Self::check(cx, "mic", "Microphone", p.devices.microphone, |s, v| {
                        s.privacy.devices.microphone = v;
                    })
                    .into_any_element(),
                    Self::small(
                        cx,
                        "Off denies it to every Flatpak app when you save; on lets them ask again.",
                    ),
                ]),
            ),
            self.row(
                "History",
                Self::stack(vec![
                    Self::check(
                        cx,
                        "recent",
                        "Remember recently used files",
                        p.remember_recent,
                        |s, v| s.privacy.remember_recent = v,
                    )
                    .into_any_element(),
                    Self::small(cx, "Off also clears the list and the palette's picks."),
                ]),
            ),
            self.row(
                "Screenshots",
                Self::stack(vec![
                    Self::check(
                        cx,
                        "redact",
                        "Black out secrets",
                        p.redact_screenshots,
                        |s, v| s.privacy.redact_screenshots = v,
                    )
                    .into_any_element(),
                    Self::small(
                        cx,
                        "Passwords, keys and tokens, card numbers, IBANs, email addresses, phone \
                         numbers, onion, wallet and public IP addresses, and password managers' \
                         windows, in your screenshots and in those apps and agents take, and \
                         in what Skydive tells a model on another computer.",
                    ),
                ]),
            ),
            self.file_search(cx),
            self.row(
                "Trash",
                self.dial(
                    cx,
                    Dial::new("trash", f32::from(p.empty_trash_days), 0.0, 365.0)
                        .suffix(" days")
                        .zero("Keep files"),
                    |s, v| s.privacy.empty_trash_days = Dial::whole(v),
                ),
            ),
            self.row(
                "Usage count",
                Self::stack(vec![
                    Self::check(
                        cx,
                        "ping",
                        "Count me as an active user",
                        p.usage_ping,
                        |s, v| s.privacy.usage_ping = v,
                    )
                    .into_any_element(),
                    Self::small(
                        cx,
                        "Once a day the system sends an anonymous id that changes every month, \
                         and nothing else about you, so the project knows how many people use it.",
                    ),
                ]),
            ),
        ];
        let apps = self.flatpak_apps(cx);
        div()
            .flex()
            .flex_col()
            .gap(px(24.0))
            .child(Self::rows(rows))
            .child(apps)
            .into_any_element()
    }
}
