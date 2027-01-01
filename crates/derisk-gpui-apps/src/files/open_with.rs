//! Choosing the app that opens a file.

use derisk_files::{OpenWith, OpeningApp};
use derisk_words::t;
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div};
use mcsapi_components_gpui::{Button, ButtonVariant, Dialog, Measure, Switch};

use super::Files;
use derisk_gpui_kit::Question;

impl Files {
    /// Finds the apps for the selected file off the window's thread, and
    /// shows them.
    pub(super) fn ask_for_app(&mut self, cx: &mut Context<Self>) {
        let Some(file) = self.app.chosen_file() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let asked = file.clone();
            let found = async move { OpenWith::of(&asked) };
            let found = cx.background_executor().spawn(found).await;
            this.update(cx, |this, cx| {
                this.app.choose_app(&file, found);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// The dialog with the apps for the file, each a button.
    pub(super) fn open_with_dialog(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let open_with = self.app.open_with.as_ref()?;
        let name = open_with.file.file_name().unwrap_or_default();
        let apps = open_with.apps.iter().enumerate().map(|(index, app)| {
            let chosen = app.clone();
            Button::new(app.label())
                .id(format!("open-with-{index}"))
                .variant(ButtonVariant::Outline)
                .on_click(cx.listener(move |this, _, _, cx| this.open_with(chosen.clone(), cx)))
                .into_any_element()
        });
        let apps: Vec<_> = apps.collect();
        let always = Switch::new("always", open_with.always)
            .label(t!("Always open such files with it"))
            .on_change(cx.listener(|this, always: &bool, _, cx| {
                if let Some(open_with) = &mut this.app.open_with {
                    open_with.always = *always;
                }
                cx.notify();
            }));
        let cancel = Button::new(t!("Cancel"))
            .variant(ButtonVariant::Ghost)
            .on_click(cx.listener(|this, _, _, cx| {
                this.app.open_with = None;
                cx.notify();
            }));
        let row = || {
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(Measure::space(8.0))
        };
        let this = cx.weak_entity();
        let dialog = Dialog::new(true, t!("Open “%{name}” with", name = name.display()))
            .on_close(move |_, cx| {
                this.update(cx, |this, cx| {
                    this.app.open_with = None;
                    cx.notify();
                })
                .ok();
            })
            .child(
                Question::column()
                    .child(row().children(apps))
                    .child(row().justify_between().child(always).child(cancel)),
            );
        Some(dialog.into_any_element())
    }

    fn open_with(&mut self, app: OpeningApp, cx: &mut Context<Self>) {
        let Some(open_with) = self.app.open_with.take() else {
            return;
        };
        self.app.error = None;
        cx.spawn(async move |this, cx| {
            let name = app.label();
            let done = async move { open_with.open(&app) };
            let done = cx.background_executor().spawn(done).await;
            this.update(cx, |this, cx| {
                if let Err(why) = done {
                    this.app.not_opened(&name, why);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }
}
