//! The About page: the system, the computer it runs on, and derisk.

mod updates;

use std::path::PathBuf;

use derisk_branding::Branding;
use derisk_system_settings::{computer::Computer, updates::Updates};
use derisk_words::t;
use gpui::{
    AnyElement, Context, Div, FontWeight, IntoElement, ParentElement, Styled, StyledImage as _,
    div, img,
};
use mcsapi_components_gpui::Measure;

use crate::SettingsWindow;
use updates::Check;

/// What the page has found out, read when it first shows.
#[derive(Default)]
pub struct About {
    facts: Option<Facts>,
    /// Who to ask for updates, on a system that has somebody.
    updates: Option<Updates>,
    check: Check,
}

/// What stays as it is while the computer runs.
#[derive(Clone)]
struct Facts {
    system: Branding,
    logo: Option<PathBuf>,
    computer: Computer,
}

impl Facts {
    fn read() -> Self {
        let system = Branding::system();
        Self {
            // As large as a screen with twice the pixels shows it.
            logo: system.logo(96),
            computer: Computer::this(),
            system,
        }
    }
}

impl SettingsWindow {
    pub(super) fn about(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let facts = self.about.facts.clone().unwrap_or_else(|| {
            Self::find_updater(cx);
            self.about.facts.insert(Facts::read()).clone()
        });
        let parts = [
            self.about_system(&facts, cx),
            self.about_computer(&facts.computer),
            self.about_derisk(),
        ];
        div()
            .flex()
            .flex_col()
            .gap(Measure::space(24.0))
            .children(parts)
            .into_any_element()
    }

    /// The system's name, the button that looks for a newer version, and the
    /// versions it has.
    fn about_system(&self, facts: &Facts, cx: &mut Context<Self>) -> AnyElement {
        let logo = facts.logo.clone().map(|logo| {
            img(logo)
                .flex_none()
                .size(Measure::control(48.0))
                .object_fit(gpui::ObjectFit::Contain)
        });
        let name = facts.system.own_name().map(|name| {
            div()
                .text_size(Measure::text(20.0))
                .font_weight(FontWeight::SEMIBOLD)
                .child(name.to_owned())
        });
        let named = div()
            .flex()
            .items_center()
            .gap(Measure::space(12.0))
            .children(logo)
            .children(name);
        let mut rows = vec![self.updating(named, cx)];
        rows.extend(self.updates_say(cx));
        rows.extend(self.known(t!("Version"), facts.system.version()));
        rows.extend(self.known(t!("Build"), facts.system.build()));
        rows.extend(self.known(t!("Kernel"), facts.computer.kernel()));
        Self::rows(rows)
    }

    fn about_computer(&self, computer: &Computer) -> AnyElement {
        let mut rows = vec![Self::heading(t!("Hardware"))];
        rows.extend(self.known(t!("Model"), computer.model()));
        rows.extend(self.known(t!("Processor"), computer.processor()));
        rows.extend(self.known(t!("Memory"), computer.memory()));
        rows.extend(self.known(t!("Graphics"), computer.graphics()));
        rows.extend(self.known(t!("Disks"), computer.disks()));
        rows.extend(self.known(t!("Firmware"), computer.firmware()));
        Self::rows(rows)
    }

    fn about_derisk(&self) -> AnyElement {
        let file = self.app.path().map_or_else(
            || t!("Not available").to_owned(),
            |path| path.display().to_string(),
        );
        Self::rows(vec![
            self.row("derisk", env!("CARGO_PKG_VERSION")),
            self.row(t!("Kept in"), file),
            self.row(t!("License"), env!("CARGO_PKG_LICENSE")),
        ])
    }

    /// A row of what is known, one under the other, or none.
    fn known<S: ToString>(
        &self,
        label: &'static str,
        values: impl IntoIterator<Item = S>,
    ) -> Option<Div> {
        let values: Vec<String> = values.into_iter().map(|value| value.to_string()).collect();
        let list = div().flex().flex_col().items_end().text_right();
        (!values.is_empty()).then(|| self.row(label, list.children(values)))
    }
}
