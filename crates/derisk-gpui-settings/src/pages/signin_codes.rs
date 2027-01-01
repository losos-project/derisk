//! The Sign-in page's verification codes and security keys.

use derisk_words::t;
use gpui::{
    AnyElement, Bounds, Context, IntoElement, ParentElement, Styled, canvas, div, fill, point, px,
    rgb, size,
};
use mcsapi_components_gpui::{Button, ButtonVariant, Input, Measure};

use crate::{SettingsWindow, field::Field};
use derisk_gpui_kit::frame::Frame;

impl SettingsWindow {
    pub(super) fn codes(&mut self, free: bool, cx: &mut Context<Self>) -> AnyElement {
        let mut parts = vec![Self::heading(t!("Verification codes")).into_any_element()];
        let ui = self.app.signin_ui();
        if let Some(recovery) = ui.recovery() {
            let text: Vec<String> = recovery.iter().map(u32::to_string).collect();
            parts.push(
                div()
                    .child(t!(
                        "Recovery codes. Each one works once instead of a code. Keep them \
                         somewhere safe; they are not shown again."
                    ))
                    .into_any_element(),
            );
            parts.push(div().child(text.join("  ")).into_any_element());
            parts.push(
                div()
                    .flex()
                    .child(Button::new(t!("I saved them")).on_click(cx.listener(
                        |this, _, _, cx| {
                            this.app.signin_ui().saved_recovery();
                            cx.notify();
                        },
                    )))
                    .into_any_element(),
            );
        } else if let Some(setup) = ui.setup() {
            parts.push(
                div()
                    .child(t!(
                        "Scan this with your authenticator app, or type the key in."
                    ))
                    .into_any_element(),
            );
            if let Some(qr) = setup.qr {
                parts.push(Self::qr(qr.width, qr.dark));
            }
            parts.push(div().child(setup.key).into_any_element());
            parts.push(self.code_entry(cx));
        } else if self.app.signin_ui().codes_on() {
            let again = Self::set_up_codes(t!("Set up again"), free, cx);
            let off = Button::new(t!("Turn off"))
                .variant(ButtonVariant::Outline)
                .enabled(free)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.app.signin_ui().turn_off();
                    cx.notify();
                }));
            let codes = Frame::actions("codes-on", t!("Verification codes"), [again, off]);
            parts = vec![codes.detail(t!("On")).into_any_element()];
        } else {
            let set_up = Self::set_up_codes(t!("Set up"), free, cx);
            let codes = Frame::actions("codes-off", t!("Verification codes"), [set_up]);
            parts = vec![codes.detail(t!("Off")).into_any_element()];
        }
        Self::section(parts).into_any_element()
    }

    /// The button that starts the setup of codes.
    fn set_up_codes(label: &'static str, free: bool, cx: &mut Context<Self>) -> Button {
        Button::new(label)
            .variant(ButtonVariant::Outline)
            .enabled(free)
            .on_click(cx.listener(|this, _, _, cx| {
                this.app.signin_ui().start_setup();
                cx.notify();
            }))
    }

    /// The field for a code from the app, and Turn on once it is right.
    fn code_entry(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let input = self.field(Field::Code, cx);
        let typed = self.typed(Field::Code, cx);
        let verified = self.app.signin_ui().code_ok(&typed);
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(Measure::space(8.0))
            .child(Input::new(&input).width(180.0))
            .child(
                Button::new(t!("Turn on"))
                    .enabled(verified)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.app.signin_ui().turn_on();
                        this.type_into(Field::Code, String::new(), cx);
                        cx.notify();
                    })),
            )
            .child(
                Button::new(t!("Cancel"))
                    .variant(ButtonVariant::Outline)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.app.signin_ui().cancel_setup();
                        this.type_into(Field::Code, String::new(), cx);
                        cx.notify();
                    })),
            )
            .into_any_element()
    }

    /// A QR code of `width` modules, dark on light whatever the theme,
    /// since that is what cameras read.
    fn qr(width: usize, dark: Vec<bool>) -> AnyElement {
        let quiet = 4.0_f32;
        let side = 200.0;
        canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                window.paint_quad(fill(bounds, rgb(0x00ff_ffff)));
                let count = |n: usize| f32::from(u16::try_from(n).unwrap_or(u16::MAX));
                let module = side / (count(width) + 2.0 * quiet);
                for (i, on) in dark.iter().enumerate() {
                    if !*on {
                        continue;
                    }
                    let (x, y) = (count(i % width) + quiet, count(i / width) + quiet);
                    let origin = bounds.origin + point(px(x * module), px(y * module));
                    let cell = Bounds::new(origin, size(px(module), px(module)));
                    window.paint_quad(fill(cell, rgb(0x0000_0000)));
                }
            },
        )
        .w(px(side))
        .h(px(side))
        .into_any_element()
    }
}
