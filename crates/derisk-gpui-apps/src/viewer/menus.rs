//! The Image Viewer's menus, the keys that do the same, and what they do.

use derisk_gpui_kit::{RightClick, RightClicked, frame::Frame, menus::Menus};
use derisk_viewer::{Step, Zoom};
use gpui::{Action, App, Context, Div, KeyBinding, Menu, MenuItem, actions, prelude::*};
use mcsapi_components_gpui::MenuBar;

use super::{Shown, Viewer};

actions!(viewer, [ZoomIn, ZoomOut, ActualSize, Fit]);

/// Opens another picture of the folder.
#[derive(Clone, Debug, PartialEq, Action)]
#[action(namespace = viewer, no_json)]
struct Turn(Step);

impl Viewer {
    pub(super) fn bind_keys(cx: &mut App) {
        let context = Some("Viewer");
        // The menus show the last of the keys that do the same.
        Menus::bind_keys(
            cx,
            [
                KeyBinding::new("left", Turn(Step::Previous), context),
                KeyBinding::new("right", Turn(Step::Next), context),
                KeyBinding::new("home", Turn(Step::First), context),
                KeyBinding::new("end", Turn(Step::Last), context),
                KeyBinding::new("ctrl-=", ZoomIn, context),
                KeyBinding::new("ctrl-+", ZoomIn, context),
                KeyBinding::new("=", ZoomIn, context),
                KeyBinding::new("+", ZoomIn, context),
                KeyBinding::new("ctrl--", ZoomOut, context),
                KeyBinding::new("-", ZoomOut, context),
                KeyBinding::new("ctrl-1", ActualSize, context),
                KeyBinding::new("1", ActualSize, context),
                KeyBinding::new("ctrl-0", Fit, context),
                KeyBinding::new("0", Fit, context),
            ],
        );
    }

    fn view(&self) -> [MenuItem; 5] {
        let shows = matches!(self.shown, Shown::Picture(_));
        let (actual, fits) = (self.zoom == Zoom::ACTUAL, self.zoom == Zoom::Fit);
        [
            MenuItem::action("Zoom in", ZoomIn).disabled(!shows),
            MenuItem::action("Zoom out", ZoomOut).disabled(!shows),
            MenuItem::separator(),
            MenuItem::action("Actual size", ActualSize)
                .checked(shows && actual)
                .disabled(!shows),
            MenuItem::action("Fit", Fit)
                .checked(shows && fits)
                .disabled(!shows),
        ]
    }

    fn go(&self) -> [MenuItem; 4] {
        let steps = [
            ("Previous", Step::Previous),
            ("Next", Step::Next),
            ("First", Step::First),
            ("Last", Step::Last),
        ];
        steps.map(|(name, step)| {
            let can = self.gallery().is_some_and(|gallery| gallery.can(step));
            MenuItem::action(name, Turn(step)).disabled(!can)
        })
    }

    pub(super) fn menus(&self) -> MenuBar {
        let [view, go] = [Menu::new("View"), Menu::new("Go")];
        MenuBar::new([view.items(self.view()), go.items(self.go())])
    }

    /// What a right click offers: all of the menus' items.
    pub(super) fn items(&self) -> Vec<MenuItem> {
        let view = self.view().into_iter();
        view.chain([MenuItem::separator()])
            .chain(self.go())
            .collect()
    }

    /// The window's root, which does what the menus and their keys say.
    pub(super) fn root(&self, cx: &mut Context<Self>) -> Div {
        Frame::root(cx)
            .key_context("Viewer")
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, Turn(step): &Turn, window, cx| {
                this.turn(*step, window, cx);
            }))
            .on_action(cx.listener(|this, _: &ZoomIn, window, cx| this.closer(1.0, window, cx)))
            .on_action(cx.listener(|this, _: &ZoomOut, window, cx| this.closer(-1.0, window, cx)))
            .on_action(cx.listener(|this, _: &ActualSize, window, cx| {
                this.zoom_to(Zoom::ACTUAL, window, cx);
            }))
            .on_action(cx.listener(|this, _: &Fit, window, cx| {
                this.zoom_to(Zoom::Fit, window, cx);
            }))
    }
}

impl RightClicked for Viewer {
    fn right_click(&mut self) -> &mut RightClick {
        &mut self.right_click
    }

    fn right_click_items(&mut self, _: &App) -> Vec<MenuItem> {
        self.items()
    }
}
