//! A system's page: what it is doing, what it is and every app it has.

use derisk_guests::{Act, GuestModel, State};
use gpui::{
    AnyElement, Context, IntoElement, ParentElement, StatefulInteractiveElement as _, Styled, div,
};
use mcsapi_components_gpui::{Button, ButtonVariant, Input};

use super::Compatibility;
use derisk_gpui_kit::frame::Frame;

impl Compatibility {
    /// The buttons beside the system's name, from the right.
    fn buttons(page: &GuestModel, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let idle = page.busy.is_none();
        let state = page.status.state;
        let act = |label: &'static str, act: Act, enabled: bool, variant| {
            Button::new(label)
                .variant(variant)
                .enabled(enabled)
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(page) = this.systems.shown_mut() {
                        page.act(act);
                        cx.notify();
                    }
                }))
                .into_any_element()
        };
        let solid = ButtonVariant::Default;
        let label = page.guest.screen_label();
        let screen = |enabled| act(label, Act::Screen, enabled, ButtonVariant::Outline);
        let mut buttons = match state {
            State::Running | State::Starting => vec![
                act("Stop", Act::Stop, idle, solid),
                screen(idle && (state == State::Running || page.guest.shows_while_starting())),
            ],
            State::Off => vec![act("Start", Act::Start, idle, solid)],
            State::New | State::Failed => {
                let label = if state == State::Failed {
                    "Try again"
                } else {
                    "Set up"
                };
                vec![act(label, Act::SetUp, idle, solid)]
            }
            State::SettingUp if page.guest.shows_while_starting() && Self::last_step(page) => {
                vec![screen(idle)]
            }
            State::SettingUp | State::Unsupported | State::Unknown => Vec::new(),
        };
        if page.status.choice {
            let label = "Choose another system";
            buttons.push(act(label, Act::Choose, idle, ButtonVariant::Outline));
        }
        buttons
    }

    /// Whether the setup is at its last step, the system's own installer.
    fn last_step(page: &GuestModel) -> bool {
        let status = &page.status;
        status.step + 1 == status.steps.len()
    }

    /// `page`'s system: its state with Start or Stop beside it, what it is,
    /// and every app it has, the person's first.
    pub(super) fn page(
        &self,
        page: &GuestModel,
        phone: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let guest = page.guest;
        let state = page.status.state;
        let buttons = Self::buttons(page, cx);
        let header = Frame::header(cx, phone, guest.name(), state.describe(), buttons);
        let column = Frame::column(guest.key()).child(header);
        if state == State::Unsupported {
            return column
                .child(Frame::card(cx).child(Frame::empty(
                    cx,
                    format!("{} is not available on this computer", guest.name()),
                    page.status.detail.clone(),
                )))
                .into_any_element();
        }
        let facts = Frame::rows(
            cx,
            vec![
                ("Device", div().child(guest.device()).into_any_element()),
                ("System", div().child(guest.system()).into_any_element()),
            ],
        );
        let column = column
            .children(Self::setup_card(page, cx))
            .child(Frame::card(cx).child(facts))
            .child(Frame::subheading(cx, "Apps"));
        let column = if page.apps.is_empty() {
            let note = Frame::body().child(Frame::note(cx, Self::no_apps(page)));
            column.child(Frame::card(cx).child(note))
        } else {
            column
                .child(Input::new(&self.search))
                .child(Frame::card(cx).child(Self::tiles(page, cx)))
        };
        column
            .child(Frame::note(cx, guest.about()))
            .into_any_element()
    }

    /// Why there is no app to open.
    fn no_apps(page: &GuestModel) -> String {
        let guest = page.guest;
        if page.status.state.is_set_up() || !guest.has_windows() {
            return guest.no_apps_note().to_owned();
        }
        format!(
            "Once {} is set up, its apps show up here and in the app grid.",
            guest.name()
        )
    }

    /// The apps that match the search as tiles that open them, wrapped.
    fn tiles(page: &GuestModel, cx: &mut Context<Self>) -> gpui::Div {
        let shown = page.matching();
        if shown.is_empty() {
            return Frame::body().child(Frame::note(cx, "No app matches."));
        }
        let idle = page.busy.is_none();
        let tiles = shown.into_iter().enumerate().map(|(index, app)| {
            let icon = app.icon.exists().then(|| app.icon.clone());
            let app = app.clone();
            Frame::tile(cx, ("app", index), &app.name, icon).on_click(cx.listener(
                move |this, _, _, cx| {
                    if idle && let Some(page) = this.systems.shown_mut() {
                        page.open(&app);
                        cx.notify();
                    }
                },
            ))
        });
        Frame::body()
            .flex_row()
            .flex_wrap()
            .children(tiles.map(IntoElement::into_any_element))
    }
}
