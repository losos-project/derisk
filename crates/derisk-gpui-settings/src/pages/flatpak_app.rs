//! One Flatpak app's permissions: the static ones, the folders it asks for
//! and the answers kept by the portals.

use derisk_settings::flatpak::{App, Context as Overrides, Grant, Key, PERMISSIONS, Portal};
use derisk_words::{Words, t};
use gpui::{AnyElement, Context, IntoElement, Styled, div, px};
use mcsapi_components_gpui::{Button, ButtonSize, ButtonVariant, Measure, Switch};

use super::flatpak_group::Group;
use crate::SettingsWindow;
use derisk_gpui_kit::frame::Frame;

impl SettingsWindow {
    /// The permissions of the app at `index` in the scanned list.
    pub(super) fn app_permissions(&mut self, index: usize, cx: &mut Context<Self>) -> AnyElement {
        let ui = self.app.privacy_ui();
        let Some(app) = ui.apps().and_then(|apps| apps.get(index)).cloned() else {
            return div().into_any_element();
        };
        let mut parts = vec![
            Self::heading(app.name.clone()).into_any_element(),
            Frame::note(
                cx,
                format!(
                    "{} · {}",
                    app.id,
                    if app.user {
                        t!("installed for you")
                    } else {
                        t!("installed for everyone")
                    }
                ),
            )
            .into_any_element(),
        ];
        parts.extend(self.switches(index, &app, cx));
        parts.push(self.portals(&app, cx));
        parts.extend(self.changes(index, app, cx));
        Self::section(parts).gap(px(0.0)).into_any_element()
    }

    /// What was changed for `app`, which opens to the way back.
    fn changes(&mut self, index: usize, app: App, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (_, answers) = self.app.privacy_ui().portal_answers(&app.id);
        let answered: Vec<Portal> = answers
            .iter()
            .flat_map(|answers| answers.keys().copied())
            .collect();
        if app.overrides.is_empty() && answered.is_empty() {
            return None;
        }
        let id = format!("changes-{}", app.id);
        let reset = Button::new(t!("Reset to app defaults"))
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Sm)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.change_app(index, |app, _| app.overrides = Overrides::default());
                for portal in &answered {
                    this.app.privacy_ui().answer_portal(&app, *portal, None);
                }
                cx.notify();
            }));
        Some(Frame::actions(id, t!("Changed by you"), [reset]).into_any_element())
    }

    /// The switches of the app at `index`, with its folders in a category.
    fn switches(&mut self, index: usize, app: &App, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let global = self.app.privacy_ui().global().clone();
        let mut files = Group::new(&app.id, t!("Files"));
        let mut rows = Vec::new();
        for perm in PERMISSIONS {
            let effective = app.effective(&global, perm.key, perm.value);
            let label = match effective {
                Some(Grant::ReadOnly) => t!("%{perm} (read-only)", perm = Words::of(perm.label)),
                _ => Words::of(perm.label).to_owned(),
            };
            let (on, what) = (effective.is_some(), (perm.key, perm.value.to_owned()));
            let row = Self::permission(cx, index, what, label, on);
            if perm.key == Key::Filesystems {
                files.push(on, row);
            } else {
                rows.push(row);
            }
        }
        for value in Self::extra_folders(app) {
            let on = app.effective(&global, Key::Filesystems, &value).is_some();
            let label = t!("Folder %{value}", value);
            let what = (Key::Filesystems, value);
            files.push(on, Self::permission(cx, index, what, label, on));
        }
        rows.push(files.show().into_any_element());
        rows
    }

    /// Folders the app asks for or was given beyond the standard ones.
    fn extra_folders(app: &App) -> Vec<String> {
        let mut seen: Vec<String> = Vec::new();
        for (value, _) in app
            .requested
            .values(Key::Filesystems)
            .chain(app.overrides.values(Key::Filesystems))
        {
            if !PERMISSIONS.iter().any(|p| p.value == value) && !seen.iter().any(|s| s == value) {
                seen.push(value.to_owned());
            }
        }
        seen
    }

    /// A switch that switches one permission of the app at `index`.
    fn permission(
        cx: &mut Context<Self>,
        index: usize,
        (key, value): (Key, String),
        label: String,
        on: bool,
    ) -> AnyElement {
        let id = format!("perm-{value}");
        let switch = Switch::new(id, on).label(label).on_change(cx.listener(
            move |this, on: &bool, _, cx| {
                let (value, on) = (value.clone(), *on);
                this.change_app(index, move |app, global| {
                    app.switch(global, key, &value, on);
                });
                cx.notify();
            },
        ));
        // In line with the names of the categories.
        let line = Self::line(switch)
            .px(Measure::space(8.0))
            .py(Measure::space(6.0));
        line.into_any_element()
    }

    /// Applies `edit` to the app at `index` and keeps the result.
    fn change_app(&mut self, index: usize, edit: impl FnOnce(&mut App, &Overrides)) {
        let ui = self.app.privacy_ui();
        let global = ui.global().clone();
        if let Some(mut app) = ui.apps().and_then(|apps| apps.get(index)).cloned() {
            edit(&mut app, &global);
            ui.save_app(index, app);
        }
    }
}
