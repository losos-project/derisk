//! The setup: what it will do, its steps, how far the one under way
//! is, and why it stopped when it did.

use derisk_guests::{GuestModel, State};
use derisk_words::t;
use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement, ParentElement, Styled,
    div,
};
use mcsapi_components_gpui::{Measure, Spinner, Tokens};

use super::Compatibility;
use derisk_gpui_kit::frame::Frame;
use derisk_gpui_wizard::{Current, steps};

impl Compatibility {
    /// What the setup will do, its progress, or why it stopped.
    pub(super) fn setup_card(page: &GuestModel, cx: &mut Context<Self>) -> Option<AnyElement> {
        if let Some(question) = page.question() {
            return Some(Self::question_card(question, cx));
        }
        let status = &page.status;
        let is_untouched = status.state == State::New || status.question().is_some();
        match status.state {
            // It was just asked for or answered, which the page says already.
            State::New | State::SettingUp if is_untouched && page.busy.is_some() => None,
            State::SettingUp => Some(Self::progress_card(page, cx)),
            State::New => Some(div().child(page.guest.setup_note()).into_any_element()),
            State::Failed => {
                let body = Frame::group()
                    .p(Measure::space(16.0))
                    .child(Self::bold(t!("Setup did not finish").to_owned()))
                    .child(status.detail.clone());
                Some(Frame::alert(cx, body).into_any_element())
            }
            _ => None,
        }
    }

    fn progress_card(page: &GuestModel, cx: &mut Context<Self>) -> AnyElement {
        let status = &page.status;
        let title = Self::bold(t!("Setting %{name} up", name = page.guest.name()));
        let mut body = Frame::group();
        if status.steps.is_empty() {
            let spinner = div().flex().items_center().gap(Measure::space(8.0));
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
            .gap(Measure::space(12.0))
            .child(div().min_w_0().child(status.doing().to_owned()));
        if let Some(percent) = status.percent {
            line = line.child(div().flex_none().child(format!("{percent:.0}%")));
        }
        body = body.child(line);
        if let Some(percent) = status.percent {
            body = body.child(Frame::meter(cx, percent / 100.0));
        }
        body.into_any_element()
    }

    pub(super) fn bold(text: String) -> gpui::Div {
        div().font_weight(FontWeight::SEMIBOLD).child(text)
    }
}
