//! What the portals remember for a Flatpak app: ask, allow or deny each.

use derisk_settings::flatpak::Portal;
use derisk_words::t;
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div, px};
use mcsapi_components_gpui::{Measure, ToggleGroup};

use crate::SettingsWindow;
use derisk_gpui_kit::frame::Frame;

impl SettingsWindow {
    /// What the portals remember for `app`.
    pub(super) fn portals(
        &mut self,
        app: &derisk_settings::flatpak::App,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let m = self.app.settings.privacy;
        let mut parts = vec![Frame::subheading(cx, t!("Asked through portals")).into_any_element()];
        match self.app.privacy_ui().portal_answers(&app.id) {
            (_, Err(e)) => parts.push(
                Frame::note(
                    cx,
                    t!("Portal permissions can't be read: %{error}", error = e),
                )
                .into_any_element(),
            ),
            (_, Ok(answers)) => {
                for portal in Portal::ALL {
                    let blocked = match portal {
                        Portal::Location => !m.devices.location,
                        Portal::Camera => !m.devices.camera,
                        Portal::Microphone => !m.devices.microphone,
                        _ => false,
                    };
                    let control = if blocked {
                        Frame::note(cx, t!("Off for every app (see Allow above)"))
                            .into_any_element()
                    } else {
                        let choices = [None, Some(true), Some(false)];
                        let now = choices
                            .iter()
                            .position(|c| *c == answers.get(&portal).copied());
                        let app = app.clone();
                        ToggleGroup::new(
                            format!("portal-{}", portal.label()),
                            [t!("Ask"), t!("Allow"), t!("Deny")],
                            now,
                        )
                        .on_select(cx.listener(move |this, pick: &Option<usize>, _, cx| {
                            if let Some(choice) = pick.and_then(|i| choices.get(i)) {
                                this.app.privacy_ui().answer_portal(&app, portal, *choice);
                            }
                            cx.notify();
                        }))
                        .into_any_element()
                    };
                    parts.push(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap(Measure::space(12.0))
                            .child(div().w(px(120.0)).child(portal.label()))
                            .child(control)
                            .into_any_element(),
                    );
                }
            }
        }
        Self::section(parts).into_any_element()
    }
}
