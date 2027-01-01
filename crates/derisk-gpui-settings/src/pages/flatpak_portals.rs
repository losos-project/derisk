//! What the portals remember for a Flatpak app: ask, allow or deny each.

use derisk_settings::flatpak::Portal;
use derisk_words::t;
use gpui::{AnyElement, Context, IntoElement};
use mcsapi_components_gpui::ToggleGroup;

use super::flatpak_group::Group;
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
        let mut group = Group::new(&app.id, t!("Camera, microphone and location"));
        match self.app.privacy_ui().portal_answers(&app.id) {
            (_, Err(e)) => group.say(
                Frame::note(
                    cx,
                    t!("Portal permissions can't be read: %{error}", error = e),
                )
                .into_any_element(),
            ),
            (_, Ok(answers)) => {
                for portal in [Portal::Camera, Portal::Microphone, Portal::Location] {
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
                    let allowed = !blocked && answers.get(&portal) == Some(&true);
                    group.push(
                        allowed,
                        Frame::stated(portal.label(), control).into_any_element(),
                    );
                }
            }
        }
        group.show().into_any_element()
    }
}
