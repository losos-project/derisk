//! Enhanced Assistance on the Assistant page: how fast it acts, what it keeps to, the
//! shortcut that opens it and where its pill is.

use derisk_settings_model::{ActionSpeed, EnhancedAssistancePrefs};
use derisk_words::t;
use gpui::{Context, Div, FontWeight, ParentElement, Styled, div, px};
use mcsapi_components_gpui::{Button, ButtonSize, ButtonVariant, Input, Tokens};

use crate::{SettingsWindow, field::Field};

impl SettingsWindow {
    pub(super) fn enhanced_assistance_rows(&mut self, cx: &mut Context<Self>) -> Vec<Div> {
        let speeds = ActionSpeed::ALL.map(|speed| (speed, speed.label()));
        let speed = self.app.settings.enhanced_assistance.speed;
        let mut rows = vec![
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .child(t!("Enhanced Assistance")),
            self.note_row(
                cx,
                t!(
                    "Enhanced Assistance sees the screen and works in your apps for you, or \
                 shows you how. It waits while you use the mouse or the keyboard, and \
                 asks before it sends or deletes something. Its models run on this \
                 computer or your LosOS box."
                ),
            ),
            self.row(
                t!("Action speed"),
                Self::choose(
                    cx,
                    "enhanced-assistance-speed",
                    &speeds,
                    speed,
                    |s, speed| {
                        s.enhanced_assistance.speed = speed;
                    },
                ),
            ),
            self.text_row(cx, t!("Instructions"), Field::EnhancedAssistanceWishes),
        ];
        let fits = self.typed_valid(Field::EnhancedAssistanceWishes, cx);
        rows.push(self.note_row(
            cx,
            if fits {
                t!("What it should always keep to, whatever you ask for.")
            } else {
                t!(
                    "That is too long. It reads this with every look at the screen, so 1000 \
                 letters is the most."
                )
            },
        ));
        rows.push(self.enhanced_assistance_shortcut(cx));
        if self.app.settings.enhanced_assistance.pill.is_some() {
            let reset = Button::new(t!("Move back to the bottom"))
                .id("enhanced-assistance-pill")
                .variant(ButtonVariant::Outline)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.app.settings.enhanced_assistance.pill = None;
                    cx.notify();
                }));
            rows.push(self.row(t!("Control pill"), reset));
        }
        rows
    }

    fn enhanced_assistance_shortcut(&mut self, cx: &mut Context<Self>) -> Div {
        let t = Tokens::get(cx);
        let input = self.field(Field::EnhancedAssistanceChord, cx);
        let settings = &self.app.settings;
        let chord = settings.enhanced_assistance.shortcut;
        let taken = chord.and_then(|chord| settings.shortcuts.lookup(chord));
        let mut control = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.0))
            .child(Input::new(&input).width(if self.phone { 150.0 } else { 200.0 }));
        if !self.typed_valid(Field::EnhancedAssistanceChord, cx) {
            control = control.child(div().text_color(t.primary).child(t!("Not a shortcut")));
        } else if let Some(taken) = taken {
            let clash = t!("Clashes with %{taken}", taken = taken.label());
            let clash = div().min_w_0().max_w_full().child(clash);
            control = control.child(clash.text_color(t.primary));
        }
        if chord != Some(EnhancedAssistancePrefs::DEFAULT_SHORTCUT) {
            control = control.child(
                Button::new(t!("Reset"))
                    .id("enhanced-assistance-shortcut")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .on_click(cx.listener(|this, _, _, cx| {
                        let chord = EnhancedAssistancePrefs::DEFAULT_SHORTCUT;
                        this.app.settings.enhanced_assistance.shortcut = Some(chord);
                        this.type_into(Field::EnhancedAssistanceChord, chord.to_string(), cx);
                    })),
            );
        }
        self.row(t!("Start and stop"), control)
    }
}
