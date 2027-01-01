//! Enhanced Assistance on the Assistant page: how fast it acts, what it keeps to, the
//! shortcut that opens it and where its pill is.

use derisk_settings_model::{ActionSpeed, EnhancedAssistancePrefs};
use derisk_words::t;
use gpui::{Context, Div, FontWeight, ParentElement, Styled, div};
use mcsapi_components_gpui::{Button, ButtonSize, ButtonVariant, Input, Measure, Tokens};

use crate::{SettingsWindow, field::Field};
use derisk_gpui_kit::frame::Frame;

impl SettingsWindow {
    pub(super) fn enhanced_assistance_rows(&mut self, cx: &mut Context<Self>) -> Vec<Div> {
        let speeds = ActionSpeed::ALL.map(|speed| (speed, speed.label()));
        let speed = self.app.settings.enhanced_assistance.speed;
        let mut rows = vec![
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .child(t!("Enhanced Assistance")),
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
        if !self.typed_valid(Field::EnhancedAssistanceWishes, cx) {
            let line = t!("That is too long: 1000 letters is the most.");
            rows.push(self.note_row(cx, line));
        }
        rows.push(self.enhanced_assistance_shortcut(cx));
        if self.app.settings.enhanced_assistance.pill.is_some() {
            let reset = Button::new(t!("Move back to the bottom"))
                .id("enhanced-assistance-pill")
                .variant(ButtonVariant::Outline)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.app.settings.enhanced_assistance.pill = None;
                    cx.notify();
                }));
            let moved = Frame::actions("pill-moved", t!("Moved by you"), [reset]);
            rows.push(self.row(t!("Control pill"), moved));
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
            .gap(Measure::space(8.0))
            .child(Input::new(&input).width(if self.phone { 150.0 } else { 200.0 }));
        if !self.typed_valid(Field::EnhancedAssistanceChord, cx) {
            control = control.child(div().text_color(t.primary).child(t!("Not a shortcut")));
        } else if let Some(taken) = taken {
            let clash = t!("Clashes with %{taken}", taken = taken.label());
            let clash = div().min_w_0().max_w_full().child(clash);
            control = control.child(clash.text_color(t.primary));
        }
        if chord != Some(EnhancedAssistancePrefs::DEFAULT_SHORTCUT) {
            let reset = Button::new(t!("Reset"))
                .id("enhanced-assistance-shortcut")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Sm)
                .on_click(cx.listener(|this, _, _, cx| {
                    let chord = EnhancedAssistancePrefs::DEFAULT_SHORTCUT;
                    this.app.settings.enhanced_assistance.shortcut = Some(chord);
                    this.type_into(Field::EnhancedAssistanceChord, chord.to_string(), cx);
                }));
            let changed = Frame::actions("shortcut-changed", t!("Changed by you"), [reset]);
            control = control.child(changed);
        }
        self.row(t!("Start and stop"), control)
    }
}
