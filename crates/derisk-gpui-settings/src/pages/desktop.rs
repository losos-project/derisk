//! The Desktop page.

use derisk_settings_model::{Layout, Vrr};
use derisk_words::t;
use gpui::{AnyElement, Context, IntoElement as _, ParentElement as _, Styled as _, div};
use mcsapi_components_gpui::Measure;

use crate::{SettingsWindow, dial::Dial};

impl SettingsWindow {
    pub(super) fn desktop(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let d = self.app.settings.desktop;
        let vrr: Vec<(Vrr, &str)> = Vrr::ALL.into_iter().map(|vrr| (vrr, vrr.label())).collect();
        let monitors = self.monitors(cx);
        let rows = Self::rows(vec![
            self.row(
                t!("Default layout"),
                Self::choose(
                    cx,
                    "layout",
                    &[(Layout::Tall, t!("Tall")), (Layout::Monocle, t!("Monocle"))],
                    d.layout,
                    |s, layout| s.desktop.layout = layout,
                ),
            ),
            self.row(
                t!("Window gaps"),
                self.dial(
                    cx,
                    Dial::new("gaps", f32::from(d.gaps), 0.0, 64.0).suffix(t!("px")),
                    |s, v| s.desktop.gaps = Dial::whole(v),
                ),
            ),
            self.row(
                t!("Workspaces"),
                self.dial(
                    cx,
                    Dial::new("workspaces", f32::from(d.workspaces), 1.0, 9.0),
                    |s, v| s.desktop.workspaces = Dial::whole(v),
                ),
            ),
            self.row(
                t!("Variable refresh rate"),
                Self::choose(cx, "vrr", &vrr, d.vrr, |s, vrr| s.desktop.vrr = vrr),
            ),
            self.row(
                t!("Quick apps"),
                Self::check(cx, "ready", t!("Keep them ready"), d.ready_apps, |s, on| {
                    s.desktop.ready_apps = on;
                }),
            ),
        ]);
        div()
            .flex()
            .flex_col()
            .gap(Measure::space(32.0))
            .children(monitors)
            .child(rows)
            .into_any_element()
    }
}
