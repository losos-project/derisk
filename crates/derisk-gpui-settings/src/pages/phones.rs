//! The Phones page: the phones connected to this computer, and the ones that
//! can be.

use derisk_connect::{Ask, Phone, Standing};
use derisk_system_settings::phones::Heard;
use derisk_words::t;
use gpui::{AnyElement, Context, Div, IntoElement, ParentElement, Styled, div};
use mcsapi_components_gpui::{Button, ButtonSize, ButtonVariant, Measure, Spinner, Switch};

use crate::SettingsWindow;
use derisk_gpui_kit::frame::Frame;

impl SettingsWindow {
    pub(super) fn phones(&mut self, cx: &mut Context<Self>) -> AnyElement {
        self.phones.poll();
        self.idle();
        let answer = match self.phones.heard() {
            None => return Spinner::new().into_any_element(),
            Some(Heard::Nothing) => {
                let line = t!("This computer cannot connect to phones.");
                return div().child(line).into_any_element();
            }
            Some(Heard::This(answer)) => answer.clone(),
        };
        let switch = Switch::new("phones", answer.on())
            .label(t!("Connect to phones"))
            .on_change(cx.listener(|this, on: &bool, _, cx| {
                this.phones.ask(Ask::Turn(*on));
                cx.notify();
            }));
        let mut parts = vec![Self::line(switch).into_any_element()];
        let (paired, near): (Vec<_>, Vec<_>) = answer.phones().iter().partition(|one| one.paired());
        let paired = paired.into_iter().map(|one| Self::phone(one, cx));
        let paired: Vec<AnyElement> = paired.collect();
        if !paired.is_empty() {
            parts.push(Self::phone_list(Self::heading(t!("Paired")), paired));
        }
        if answer.on() {
            let head = div()
                .flex()
                .items_center()
                .gap(Measure::space(12.0))
                .child(Self::heading(t!("Nearby")))
                .child(Spinner::new());
            let near = near.into_iter().map(|one| Self::phone(one, cx));
            parts.push(Self::phone_list(head, near.collect()));
        }
        Self::section(parts)
            .gap(Measure::space(28.0))
            .into_any_element()
    }

    fn phone_list(head: Div, phones: Vec<AnyElement>) -> AnyElement {
        let parts = std::iter::once(head.into_any_element()).chain(phones);
        Self::section(parts.collect())
            .gap(Measure::space(12.0))
            .into_any_element()
    }

    /// A phone's name, how it is, and what can be done with it.
    fn phone(phone: &Phone, cx: &mut Context<Self>) -> AnyElement {
        let (line, label) = match phone.standing() {
            Standing::Near => (None, t!("Pair")),
            Standing::Refused => (Some(t!("Not paired").to_owned()), t!("Pair")),
            Standing::Asking(code) if code.is_empty() => {
                (Some(t!("Connecting…").to_owned()), t!("Cancel"))
            }
            Standing::Asking(code) => {
                let line = t!("Accept on the phone if it shows %{code}", code = code);
                (Some(line), t!("Cancel"))
            }
            Standing::Away => (Some(t!("Not connected").to_owned()), t!("Forget")),
            Standing::Connected => (Some(t!("Connected").to_owned()), t!("Forget")),
        };
        let target = phone.clone();
        let button = Button::new(label)
            .id(format!("phone-{}", phone.id()))
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Sm)
            .on_click(cx.listener(move |this, _, _, cx| {
                let id = target.id().to_owned();
                match target.standing() {
                    Standing::Near | Standing::Refused => this.phones.ask(Ask::Pair(id)),
                    Standing::Asking(_) => this.phones.ask(Ask::Cancel(id)),
                    Standing::Away | Standing::Connected => {
                        this.phones.leave(Some(target.clone()));
                    }
                }
                cx.notify();
            }));
        let name = phone.name().to_owned();
        let head = div()
            .py(Measure::space(4.0))
            .child(div().truncate().child(name.clone()))
            .children(line);
        // What was asked of a phone can be taken back without opening it.
        let asking = matches!(phone.standing(), Standing::Asking(_));
        Frame::actions(format!("line-{}", phone.id()), name, [button])
            .header(head)
            .default_open(asking)
            .into_any_element()
    }
}
