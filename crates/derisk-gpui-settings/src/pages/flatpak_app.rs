//! One Flatpak app's permissions: the static ones, the folders it asks for
//! and the answers kept by the portals.

use derisk_settings::flatpak::{App, Context as Overrides, Grant, Key, PERMISSIONS, Permission};
use derisk_words::{Words, t};
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div, px};
use mcsapi_components_gpui::{Button, ButtonSize, ButtonVariant, Measure, Switch};

use super::flatpak_group::Group;
use crate::SettingsWindow;
use derisk_gpui_kit::frame::Frame;

impl SettingsWindow {
    /// The permissions of the app at `index` in the scanned list.
    pub(super) fn app_permissions(&mut self, index: usize, cx: &mut Context<Self>) -> AnyElement {
        let ui = self.app.privacy_ui();
        let jit = ui.has_jit_switch(index).then_some(Permission::jit());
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
        parts.extend(
            self.permission_groups(index, &app, jit, cx)
                .into_iter()
                .map(Group::show),
        );
        parts.push(self.portals(&app, cx));
        if !app.overrides.is_empty() {
            let reset = Button::new(t!("Reset to app defaults"))
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Sm)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.change_app(index, |app, _| app.overrides = Overrides::default());
                    cx.notify();
                }));
            parts.push(
                Frame::actions(format!("changes-{}", app.id), t!("Changed by you"), [reset])
                    .into_any_element(),
            );
        }
        Self::section(parts).gap(px(0.0)).into_any_element()
    }

    /// What the app at `index` may do, by category.
    fn permission_groups(
        &mut self,
        index: usize,
        app: &App,
        jit: Option<Permission>,
        cx: &mut Context<Self>,
    ) -> Vec<Group> {
        let global = self.app.privacy_ui().global().clone();
        let mut groups: Vec<Group> = Vec::new();
        for perm in PERMISSIONS.into_iter().chain(jit) {
            let effective = app.effective(&global, perm.key, perm.value);
            let requested = app
                .requested
                .get(perm.key, perm.value)
                .is_some_and(|g| g != Grant::No);
            let label = match effective {
                Some(Grant::ReadOnly) => t!("%{perm} (read-only)", perm = Words::of(perm.label)),
                _ => Words::of(perm.label).to_owned(),
            };
            let note = match (requested, app.overrides.get(perm.key, perm.value)) {
                (_, Some(_)) => t!("changed by you"),
                (true, None) => t!("asked for by the app"),
                (false, None) => "",
            };
            let on = effective.is_some();
            let what = (perm.key, perm.value.to_owned());
            let row = Self::permission(cx, index, what, label, on, note);
            if groups.last().is_none_or(|group| !group.is(perm.group)) {
                // The app's own folders end the category of the files.
                if let Some(files) = groups.last_mut().filter(|group| group.holds_files()) {
                    self.own_folders(index, app, files, cx);
                }
                groups.push(Group::new(&app.id, perm));
            }
            if let Some(group) = groups.last_mut() {
                group.push(on, row);
            }
        }
        if let Some(last) = groups.last_mut().filter(|_| !app.bus_names.is_empty()) {
            let names = app.bus_names.join(", ");
            let count = app.bus_names.len();
            let says = t!("May talk to %{count} D-Bus names: %{names}", count, names);
            last.say(Frame::note(cx, says).w_full().into_any_element());
        }
        groups
    }

    /// Adds the folders `app` asks for or was given to its `files`.
    fn own_folders(&mut self, index: usize, app: &App, files: &mut Group, cx: &mut Context<Self>) {
        let global = self.app.privacy_ui().global().clone();
        for value in Self::extra_folders(app) {
            let on = app.effective(&global, Key::Filesystems, &value).is_some();
            let label = t!("Folder %{value}", value);
            let what = (Key::Filesystems, value);
            files.push(on, Self::permission(cx, index, what, label, on, ""));
        }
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
        note: &'static str,
    ) -> AnyElement {
        let id = format!("perm-{value}");
        let mut row = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(Measure::space(10.0))
            .child(Switch::new(id, on).label(label).on_change(cx.listener(
                move |this, on: &bool, _, cx| {
                    let (value, on) = (value.clone(), *on);
                    this.change_app(index, move |app, global| {
                        app.switch(global, key, &value, on);
                    });
                    cx.notify();
                },
            )));
        if !note.is_empty() {
            row = row.child(Frame::note(cx, note));
        }
        row.into_any_element()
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
