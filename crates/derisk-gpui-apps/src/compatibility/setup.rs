//! The setup's card: what it will do, its steps, how far the one under way
//! is, and why it stopped when it did.

use derisk_guests::{GuestModel, State};
use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement, ParentElement, Styled,
    div, px,
};
use mcsapi_components_gpui::{Spinner, Tokens};

use super::Compatibility;
use derisk_gpui_kit::frame::Frame;
use derisk_gpui_wizard::{Current, steps};

impl Compatibility {
    /// What the setup will do, its progress, or why it stopped.
    pub(super) fn setup_card(page: &GuestModel, cx: &mut Context<Self>) -> Option<AnyElement> {
        match page.status.state {
            State::SettingUp => Some(Self::progress_card(page, cx)),
            State::New if page.busy.is_some() => Some(Self::progress_card(page, cx)),
            State::New => {
                let body = Frame::body().child(page.guest.setup_note());
                Some(Frame::card(cx).child(body).into_any_element())
            }
            State::Failed => {
                let body = Frame::body()
                    .child(Self::bold("Setup did not finish".to_owned()))
                    .child(page.status.detail.clone());
                Some(Frame::striped_card(cx, Tokens::get(cx).destructive, body).into_any_element())
            }
            _ => None,
        }
    }

    fn progress_card(page: &GuestModel, cx: &mut Context<Self>) -> AnyElement {
        let status = &page.status;
        let guest = page.guest;
        let title = Self::bold(format!("Setting {} up", guest.name()));
        let mut body = Frame::body();
        if status.steps.is_empty() {
            let spinner = div().flex().items_center().gap(px(8.0));
            body = body.child(spinner.child(Spinner::new()).child(title));
        } else {
            body = body.child(title).child(steps(
                &Tokens::get(cx),
                status.steps.iter().map(String::as_str),
                status.step,
                Current::Rests,
            ));
        }
        let mut line = div()
            .id("setup-progress")
            .flex()
            .justify_between()
            .gap(px(12.0))
            .child(div().min_w_0().child(status.doing().to_owned()));
        if let Some(percent) = status.percent {
            line = line.child(div().flex_none().child(format!("{percent:.0}%")));
        }
        body = body.child(line);
        if let Some(percent) = status.percent {
            body = body.child(Frame::meter(cx, percent / 100.0));
        }
        let note = Frame::note(cx, guest.setup_note());
        Frame::card(cx).child(body.child(note)).into_any_element()
    }

    fn bold(text: String) -> gpui::Div {
        div().font_weight(FontWeight::SEMIBOLD).child(text)
    }
}
