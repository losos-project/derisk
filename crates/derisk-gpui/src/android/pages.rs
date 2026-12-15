//! The Android pages: the Pixel, and every app on it.

use derisk_android::{
    Act, AndroidApp, State,
    model::{DEVICE, SYSTEM},
};
use gpui::{
    AnyElement, Context, FontWeight, IntoElement, ParentElement, StatefulInteractiveElement as _,
    Styled, div,
};
use mcsapi_components_gpui::{Button, ButtonVariant, Input, Spinner, Tokens};

use super::Android;
use crate::frame::Frame;

impl Android {
    /// The buttons beside the Pixel's name, from the right.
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
        match state {
            State::Running | State::Starting => vec![
                act("Stop", Act::Stop, idle, solid),
                act(
                    "Show phone",
                    Act::Phone,
                    idle && state == State::Running,
                    ButtonVariant::Outline,
                ),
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
            State::SettingUp | State::Unsupported | State::Unknown => Vec::new(),
        }
    }

    /// The setup's progress, or why it stopped or cannot be.
    fn setup_card(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let t = Tokens::get(cx);
        let bold = |text: &'static str| div().font_weight(FontWeight::SEMIBOLD).child(text);
        match self.model.status.state {
            State::SettingUp | State::New => Some(
                Frame::card(cx)
                    .child(
                        Frame::body()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(gpui::px(8.0))
                                    .child(Spinner::new())
                                    .child(bold("Setting Android up")),
                            )
                            .child(self.model.setup_detail().to_owned())
                            .child(Frame::note(
                                cx,
                                "Android is downloaded from Google the first time, about 3 GB, \
                                 and the Pixel then starts for the first time. It carries on \
                                 while this window is closed, and a notification says when it \
                                 is ready.",
                            )),
                    )
                    .into_any_element(),
            ),
            State::Failed => Some(
                Frame::striped_card(
                    cx,
                    t.destructive,
                    Frame::body()
                        .child(bold("Setup did not finish"))
                        .child(self.model.status.detail.clone()),
                )
                .into_any_element(),
            ),
            _ => None,
        }
    }

    /// The Pixel: its state with Start or Stop beside it, what it is, and
    /// the apps the person installed.
    pub(super) fn home(&self, phone: bool, cx: &mut Context<Self>) -> AnyElement {
        let state = self.model.status.state;
        let buttons = self.home_buttons(cx);
        let header = Frame::header(cx, phone, DEVICE, state.describe(), buttons);
        let mut column = Frame::column("android-home").child(header);
        if state == State::Unsupported {
            return column
                .child(Frame::card(cx).child(Frame::empty(
                    cx,
                    "Android is not available on this computer",
                    self.model.status.detail.clone(),
                )))
                .into_any_element();
        }
        column = column.children(self.setup_card(cx));
        let facts = Frame::rows(
            cx,
            vec![
                ("Device", div().child(DEVICE).into_any_element()),
                ("System", div().child(SYSTEM).into_any_element()),
                ("State", div().child(state.describe()).into_any_element()),
            ],
        );
        let installed: Vec<&AndroidApp> = self.model.installed().collect();
        let apps = if installed.is_empty() {
            Frame::body().child(Frame::note(
                cx,
                if state.is_set_up() {
                    "Apps you install from Google Play, or by opening an APK in Files, show \
                     up here and in the app grid."
                } else {
                    "Once Android is set up, the apps you install show up here and in the \
                     app grid."
                },
            ))
        } else {
            self.tiles(&installed, cx)
        };
        column
            .child(Frame::card(cx).child(facts))
            .child(Frame::subheading(cx, "Your apps"))
            .child(Frame::card(cx).child(apps))
            .child(Frame::note(
                cx,
                "Each app opens in a window of its own. Android runs in a virtual Pixel of \
                 yours: its apps see its files, not this computer's.",
            ))
            .into_any_element()
    }

    /// Every app on the Pixel, the person's first, with a search field.
    pub(super) fn apps_page(&self, phone: bool, cx: &mut Context<Self>) -> AnyElement {
        let shown = self.model.matching();
        let body = if self.model.apps.is_empty() {
            Frame::empty(
                cx,
                "No apps yet",
                "The Pixel lists its apps once it has started.",
            )
        } else if shown.is_empty() {
            Frame::body().child(Frame::note(cx, "No app matches."))
        } else {
            self.tiles(&shown, cx)
        };
        Frame::column("android-apps")
            .child(Frame::header(
                cx,
                phone,
                "Apps",
                "Everything on the Pixel. Each opens in a window of its own.",
                Vec::new(),
            ))
            .child(Input::new(&self.search))
            .child(Frame::card(cx).child(body))
            .into_any_element()
    }

    /// `apps` as tiles that open them, wrapped.
    fn tiles(&self, apps: &[&AndroidApp], cx: &mut Context<Self>) -> gpui::Div {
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
