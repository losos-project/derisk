//! Looking for a newer version of the system.

use derisk_gpui_kit::frame::Frame;
use derisk_system_settings::updates::{Newest, Updates};
use derisk_words::t;
use gpui::{Context, Div, ParentElement, Styled, div};
use mcsapi_components_gpui::{Button, ButtonVariant, Measure, Spinner};

use super::Facts;
use crate::SettingsWindow;

/// Where looking for a newer version is.
#[derive(Default)]
pub(super) enum Check {
    /// Nobody asked yet.
    #[default]
    Unasked,
    /// The answer has not come.
    Asking,
    /// What came of it.
    Said(Result<Newest, String>),
}

impl SettingsWindow {
    /// Finds out off the window's thread whether anybody can be asked for
    /// updates: the service that knows is started for it.
    pub(super) fn find_updater(cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let found = cx
                .background_executor()
                .spawn(async { Updates::of_system() });
            let found = found.await;
            this.update(cx, |this, cx| {
                this.about.updates = found;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// `named`, with the button at the window's edge where the system can be
    /// asked for updates.
    pub(super) fn updating(&self, named: Div, cx: &mut Context<Self>) -> Div {
        if self.about.updates.is_none() {
            return named;
        }
        let asking = matches!(self.about.check, Check::Asking);
        let button = Button::new(t!("Check updates"))
            .variant(ButtonVariant::Outline)
            .enabled(!asking)
            .on_click(cx.listener(|this, _, _, cx| this.ask_for_updates(cx)));
        let side = div()
            .flex()
            .items_center()
            .gap(Measure::space(8.0))
            .children(asking.then(Spinner::new))
            .child(button);
        Frame::stated(named, side)
    }

    /// What came of looking, under the name.
    pub(super) fn updates_say(&self, cx: &Context<Self>) -> Option<Div> {
        let Check::Said(said) = &self.about.check else {
            return None;
        };
        let line = match said {
            Ok(Newest::Runs) => t!("Up to date").to_owned(),
            Ok(Newest::Starts(version)) => {
                t!("%{version} is installed. Restart to use it.", version)
            }
            Ok(Newest::Waits(version)) => t!("%{version} is available.", version),
            Err(error) => {
                let line = t!("Could not check for updates: %{error}", error);
                return Some(Self::failure(cx, line));
            }
        };
        Some(div().child(line))
    }

    fn ask_for_updates(&mut self, cx: &mut Context<Self>) {
        let Some(updates) = self.about.updates.clone() else {
            return;
        };
        let facts = self.about.facts.as_ref();
        let running = facts.and_then(|facts: &Facts| facts.system.build().map(str::to_owned));
        self.about.check = Check::Asking;
        cx.spawn(async move |this, cx| {
            let asked = async move { updates.newest(running.as_deref()) };
            let said = cx.background_executor().spawn(asked).await;
            this.update(cx, |this, cx| {
                this.about.check = Check::Said(said);
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }
}
