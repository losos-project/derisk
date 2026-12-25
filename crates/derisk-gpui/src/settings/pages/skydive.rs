//! Skydive on the Assistant page: how fast it acts, what it keeps to, the
//! shortcut that opens it and where its pill is.

use derisk_settings::{ActionSpeed, SkydivePrefs};
use gpui::{Context, Div, FontWeight, ParentElement, Styled, div, px};
use mcsapi_components_gpui::{Button, ButtonSize, ButtonVariant, Input, Tokens};

use crate::settings::{SettingsWindow, field::Field};

impl SettingsWindow {
    pub(super) fn skydive_rows(&mut self, cx: &mut Context<Self>) -> Vec<Div> {
        let speeds = ActionSpeed::ALL.map(|speed| (speed, speed.label()));
        let speed = self.app.settings.skydive.speed;
        let mut rows = vec![
            div().font_weight(FontWeight::SEMIBOLD).child("Skydive"),
            self.note_row(
                cx,
                "Skydive sees the screen and works in your apps for you, or shows you \
                 how. It waits while you use the mouse or the keyboard, and asks before \
                 it sends or deletes something. Its models run on this computer or your \
                 LosOS box.",
            ),
            self.row(
                "Action speed",
                Self::choose(cx, "skydive-speed", &speeds, speed, |s, speed| {
                    s.skydive.speed = speed;
                }),
            ),
            self.text_row(cx, "Instructions", Field::SkydiveWishes),
        ];
        let fits = self.typed_valid(Field::SkydiveWishes, cx);
        rows.push(self.note_row(
            cx,
            if fits {
                "What it should always keep to, whatever you ask for."
            } else {
                "That is too long. It reads this with every look at the screen, so 1000 \
                 letters is the most."
            },
        ));
        rows.push(self.skydive_shortcut(cx));
        if self.app.settings.skydive.pill.is_some() {
            let reset = Button::new("Move back to the bottom")
                .id("skydive-pill")
                .variant(ButtonVariant::Outline)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.app.settings.skydive.pill = None;
                    cx.notify();
                }));
            rows.push(self.row("Control pill", reset));
        }
        rows
    }

    fn skydive_shortcut(&mut self, cx: &mut Context<Self>) -> Div {
        let t = Tokens::get(cx);
        let input = self.field(Field::SkydiveChord, cx);
        let settings = &self.app.settings;
        let chord = settings.skydive.shortcut;
        let taken = chord.and_then(|chord| settings.shortcuts.lookup(chord));
        let mut control = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.0))
            .child(Input::new(&input).width(if self.phone { 150.0 } else { 200.0 }));
        if !self.typed_valid(Field::SkydiveChord, cx) {
            control = control.child(div().text_color(t.primary).child("Not a shortcut"));
        } else if let Some(taken) = taken {
            let clash = format!("Clashes with {}", taken.label());
            let clash = div().min_w_0().max_w_full().child(clash);
            control = control.child(clash.text_color(t.primary));
        }
        if chord != Some(SkydivePrefs::DEFAULT_SHORTCUT) {
            control = control.child(
                Button::new("Reset")
                    .id("skydive-shortcut")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .on_click(cx.listener(|this, _, _, cx| {
                        let chord = SkydivePrefs::DEFAULT_SHORTCUT;
                        this.app.settings.skydive.shortcut = Some(chord);
                        this.type_into(Field::SkydiveChord, chord.to_string(), cx);
                    })),
            );
        }
        self.row("Start and stop", control)
    }
}
