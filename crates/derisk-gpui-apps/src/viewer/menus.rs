//! The Image Viewer's menus, the keys that do the same, and what they do.

use derisk_gpui_kit::{frame::Frame, menus::Menus};
use derisk_viewer::{Step, Zoom};
use gpui::{Action, App, Context, Div, KeyBinding, Menu, MenuItem, Window, actions, prelude::*};
use mcsapi_components_gpui::MenuBar;

use super::Viewer;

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

    pub(super) fn menus(&self, window: &Window) -> MenuBar {
        let shows = self.scale(window).is_some();
        let (actual, fits) = (self.zoom == Zoom::ACTUAL, self.zoom == Zoom::Fit);
        let view = [
            MenuItem::action("Zoom in", ZoomIn).disabled(!shows),
            MenuItem::action("Zoom out", ZoomOut).disabled(!shows),
            MenuItem::separator(),
            MenuItem::action("Actual size", ActualSize)
                .checked(shows && actual)
                .disabled(!shows),
            MenuItem::action("Fit", Fit)
                .checked(shows && fits)
                .disabled(!shows),
        ];
        let steps = [
            ("Previous", Step::Previous),
            ("Next", Step::Next),
            ("First", Step::First),
            ("Last", Step::Last),
        ];
        let go = steps.map(|(name, step)| {
            let can = self.gallery().is_some_and(|gallery| gallery.can(step));
            MenuItem::action(name, Turn(step)).disabled(!can)
        });
        MenuBar::new([Menu::new("View").items(view), Menu::new("Go").items(go)])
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
