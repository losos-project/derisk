//! The Privacy page: the privacy display, devices, history, screenshots,
//! file search, trash and the count. Flatpak apps are under them.

use gpui::{AnyElement, Context, Div, IntoElement, ParentElement, Styled, div, px};
use mcsapi_components_gpui::{Button, ButtonVariant};

use crate::{SettingsWindow, dial::Dial};

impl SettingsWindow {
    pub(super) fn privacy(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.app.settings.privacy;
        let mut rows = vec![
            self.privacy_display(cx),
            self.sensors(cx),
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
        ];
        rows.extend(self.counting(cx));
        let apps = self.flatpak_apps(cx);
        div()
            .flex()
            .flex_col()
            .gap(px(24.0))
            .child(Self::rows(rows))
            .child(apps)
            .into_any_element()
    }

    /// The switch for the system's pings, beside what the system says about
    /// them. A system that says nothing has none to turn on.
    fn counting(&self, cx: &mut Context<Self>) -> Option<Div> {
        let address = self.app.notice().address()?.to_owned();
        Some(self.row(
            "Counting",
            Self::stack(vec![
                Self::check(
                    cx,
                    "ping",
                    "Count this computer once a day",
                    self.app.settings.privacy.ping,
                    |s, v| s.privacy.ping = v,
                )
                .into_any_element(),
                Button::new("Privacy policy")
                    .variant(ButtonVariant::Outline)
                    .on_click(move |_, _, cx| cx.open_url(&address))
                    .into_any_element(),
            ]),
        ))
    }

    fn sensors(&self, cx: &mut Context<Self>) -> Div {
        let p = self.app.settings.privacy.devices;
        self.row(
            "Devices",
            Self::stack(vec![
                Self::check(cx, "location", "Location services", p.location, |s, v| {
                    s.privacy.devices.location = v;
                })
                .into_any_element(),
                Self::check(cx, "camera", "Camera", p.camera, |s, v| {
                    s.privacy.devices.camera = v;
                })
                .into_any_element(),
                Self::check(cx, "mic", "Microphone", p.microphone, |s, v| {
                    s.privacy.devices.microphone = v;
                })
                .into_any_element(),
                Self::small(
                    cx,
                    "Off denies it to every Flatpak app when you save; on lets them ask again.",
                ),
            ]),
        )
    }
}
