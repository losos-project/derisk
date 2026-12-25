//! The pages: the system, and every app it has.

use derisk_guests::{Act, Guest, GuestApp, State};
use gpui::{
    AnyElement, Context, IntoElement, ParentElement, StatefulInteractiveElement as _, Styled, div,
};
use mcsapi_components_gpui::{Button, ButtonVariant, Input};

use super::GuestView;
use derisk_gpui_kit::frame::Frame;

impl GuestView {
    /// The buttons beside the system's name, from the right.
    fn home_buttons(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let idle = self.model.busy.is_none();
        let state = self.model.status.state;
        let act = |label: &'static str, act: Act, enabled: bool, variant| {
            Button::new(label)
                .variant(variant)
                .enabled(enabled)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.model.act(act);
                    cx.notify();
                }))
                .into_any_element()
        };
        let solid = ButtonVariant::Default;
        let label = self.model.guest.screen_label();
        let screen = |enabled| act(label, Act::Screen, enabled, ButtonVariant::Outline);
        let mut buttons = match state {
            State::Running | State::Starting => vec![
                act("Stop", Act::Stop, idle, solid),
                screen(idle && (state == State::Running || self.shows_while_starting())),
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
            State::SettingUp if self.shows_while_starting() && self.last_step() => {
                vec![screen(idle)]
            }
            State::SettingUp | State::Unsupported | State::Unknown => Vec::new(),
        };
        if self.model.status.choice {
            let label = "Choose another system";
            buttons.push(act(label, Act::Choose, idle, ButtonVariant::Outline));
        }
        buttons
    }

    /// A PC and a Mac have a screen as they start and install themselves;
    /// the phone's shows only once Android is up.
    fn shows_while_starting(&self) -> bool {
        self.model.guest != Guest::Android
    }

    /// Whether the setup is at its last step, the system's own installer.
    fn last_step(&self) -> bool {
        let status = &self.model.status;
        status.step + 1 == status.steps.len()
    }

    /// The system: its state with Start or Stop beside it, what it is, and
    /// the apps the person installed.
    pub(super) fn home(&self, phone: bool, cx: &mut Context<Self>) -> AnyElement {
        let guest = self.model.guest;
        let state = self.model.status.state;
        let buttons = self.home_buttons(cx);
        let header = Frame::header(cx, phone, guest.device(), state.describe(), buttons);
        let mut column = Frame::column("guest-home").child(header);
        if state == State::Unsupported {
            return column
                .child(Frame::card(cx).child(Frame::empty(
                    cx,
                    format!("{} is not available on this computer", guest.name()),
                    self.model.status.detail.clone(),
                )))
                .into_any_element();
        }
        column = column.children(self.setup_card(cx));
        let facts = Frame::rows(
            cx,
            vec![
                ("Device", div().child(guest.device()).into_any_element()),
                ("System", div().child(guest.system()).into_any_element()),
                ("State", div().child(state.describe()).into_any_element()),
            ],
        );
        let installed: Vec<&GuestApp> = self.model.installed().collect();
        let apps = if installed.is_empty() {
            Frame::body().child(Frame::note(
                cx,
                if state.is_set_up() || guest == Guest::PureDarwin {
                    guest.no_apps_note().to_owned()
                } else {
                    format!(
                        "Once {} is set up, its apps show up here and in the app grid.",
                        guest.name()
                    )
                },
            ))
        } else {
            self.tiles(&installed, cx)
        };
        column
            .child(Frame::card(cx).child(facts))
            .child(Frame::subheading(cx, "Your apps"))
            .child(Frame::card(cx).child(apps))
            .child(Frame::note(cx, guest.about()))
            .into_any_element()
    }

    /// Every app it has, the person's first, with a search field.
    pub(super) fn apps_page(&self, phone: bool, cx: &mut Context<Self>) -> AnyElement {
        let shown = self.model.matching();
        let body = if self.model.apps.is_empty() {
            Frame::empty(
                cx,
                "No apps yet",
                match self.model.guest {
                    Guest::PureDarwin => Guest::PureDarwin.no_apps_note().to_owned(),
                    guest => format!("{} lists its apps once it has started.", guest.machine()),
                },
            )
        } else if shown.is_empty() {
            Frame::body().child(Frame::note(cx, "No app matches."))
        } else {
            self.tiles(&shown, cx)
        };
        Frame::column("guest-apps")
            .child(Frame::header(
                cx,
                phone,
                "Apps",
                "Each opens in a window of its own.",
                Vec::new(),
            ))
            .child(Input::new(&self.search))
            .child(Frame::card(cx).child(body))
            .into_any_element()
    }

    /// `apps` as tiles that open them, wrapped.
    fn tiles(&self, apps: &[&GuestApp], cx: &mut Context<Self>) -> gpui::Div {
        let idle = self.model.busy.is_none();
        let tiles = apps.iter().enumerate().map(|(index, app)| {
            let icon = app.icon.exists().then(|| app.icon.clone());
            let app = (*app).clone();
            Frame::tile(cx, ("app", index), &app.name, icon).on_click(cx.listener(
                move |this, _, _, cx| {
                    if idle {
                        this.model.open(&app);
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
