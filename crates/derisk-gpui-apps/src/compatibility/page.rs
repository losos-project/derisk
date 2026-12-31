//! A system's page: what it is doing, what it is and every app it has.

use derisk_guests::{Act, GuestModel, State};
use gpui::{
    AnyElement, Context, IntoElement, ParentElement, StatefulInteractiveElement as _, Styled, div,
};
use mcsapi_components_gpui::{Button, ButtonVariant, Input};

use super::Compatibility;
use derisk_gpui_kit::frame::Frame;

/// Something the system shown can be asked for, by its button or the menu.
#[derive(Clone, Copy)]
pub(super) struct Offer {
    pub(super) label: &'static str,
    pub(super) act: Act,
    pub(super) enabled: bool,
}

impl Compatibility {
    /// What `page`'s system can be asked for, the main thing first.
    pub(super) fn offers(page: &GuestModel) -> Vec<Offer> {
        let idle = page.busy.is_none();
        let state = page.status.state;
        let offer = |label, act| Offer {
            label,
            act,
            enabled: idle,
        };
        let screen = offer(page.guest.screen_label(), Act::Screen);
        let mut offers = match state {
            State::Running | State::Starting => vec![
                offer("Stop", Act::Stop),
                Offer {
                    enabled: idle && (state == State::Running || page.guest.shows_while_starting()),
                    ..screen
                },
            ],
            State::Off => vec![offer("Start", Act::Start)],
            State::Failed => vec![offer("Try again", Act::SetUp)],
            State::New => vec![offer("Set up", Act::SetUp)],
            State::SettingUp if page.guest.shows_while_starting() && Self::last_step(page) => {
                vec![screen]
            }
            State::SettingUp | State::Unsupported | State::Unknown => Vec::new(),
        };
        if page.status.choice {
            offers.push(offer("Choose another system", Act::Choose));
        }
        offers
    }

    /// The buttons beside the system's name, from the right.
    fn buttons(page: &GuestModel, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let offers = Self::offers(page).into_iter().map(|offer| {
            let variant = match offer.act {
                Act::Screen | Act::Choose => ButtonVariant::Outline,
                Act::SetUp | Act::Start | Act::Stop => ButtonVariant::Default,
            };
            Button::new(offer.label)
                .variant(variant)
                .enabled(offer.enabled)
                .on_click(cx.listener(move |this, _, _, cx| this.tell(offer.act, cx)))
                .into_any_element()
        });
        offers.collect()
    }

    /// What the system was asked for and is doing, or why it could not.
    fn progress(page: &GuestModel, cx: &mut Context<Self>) -> Option<gpui::Div> {
        if let Some(busy) = &page.busy {
            return Some(Frame::working(cx, busy.clone(), Vec::new(), Vec::new()));
        }
        let why = page.said.as_ref()?.as_ref().err()?.clone();
        let dismiss = Button::new("Dismiss")
            .variant(ButtonVariant::Ghost)
            .on_click(cx.listener(|this, _, _, cx| {
                if let Some(page) = this.systems.shown_mut() {
                    page.said = None;
                }
                cx.notify();
            }));
        Some(Frame::failed(cx, why, vec![dismiss.into_any_element()]))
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
        let done = page.said.clone().and_then(Result::ok).unwrap_or_default();
        let apps = (!page.apps.is_empty()).then(|| page.count_text());
        let state_words = state.describe().to_owned();
        let facts = Frame::facts([state_words, apps.unwrap_or_default(), done]);
        let header = Frame::header(cx, phone, guest.name(), facts, buttons);
        let column = Frame::column(guest.key())
            .child(header)
            .children(Self::progress(page, cx));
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
