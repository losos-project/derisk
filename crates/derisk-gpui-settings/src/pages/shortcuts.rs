//! The Shortcuts page: every rebindable shortcut as a field, by group.

use derisk_settings_model::{Group, Shortcut};
use derisk_words::t;
use gpui::{AnyElement, Context, Div, FontWeight, ParentElement, Styled, div};
use mcsapi_components_gpui::{Button, ButtonSize, ButtonVariant, Input, Measure, Tokens};

use crate::{SettingsWindow, field::Field};
use derisk_gpui_kit::frame::Frame;

impl SettingsWindow {
    pub(super) fn shortcuts(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let clashes = self.app.settings.shortcuts.clashes();
        let mut rows = Vec::new();
        for group in Group::ALL {
            rows.push(div().font_weight(FontWeight::SEMIBOLD).child(group.label()));
            for shortcut in Shortcut::ALL.into_iter().filter(|s| s.group() == group) {
                rows.push(self.shortcut_row(shortcut, clashes.contains(&shortcut), cx));
            }
        }
        Self::rows(rows)
    }

    fn shortcut_row(&mut self, shortcut: Shortcut, clash: bool, cx: &mut Context<Self>) -> Div {
        let t = Tokens::get(cx);
        let field = Field::Chord(shortcut);
        let input = self.field(field, cx);
        let typed = self.typed(field, cx);
        let mut control = div()
            .w_full()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_end()
            .gap(Measure::space(8.0));
        if !field.valid(&typed) {
            control = control.child(div().text_color(t.primary).child(t!("Not a shortcut")));
        }
        if clash {
            control = control.child(div().text_color(t.primary).child(t!("Clashes")));
        }
        let input = Input::new(&input).width(if self.phone { 150.0 } else { 200.0 });
        control = control.child(input);
        if self.app.settings.shortcuts.get(shortcut) != Some(shortcut.default_keys()) {
            let reset = Button::new(t!("Reset"))
                .id(shortcut.id())
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Sm)
                .on_click(cx.listener(move |this, _, _, cx| {
                    let keys = shortcut.default_keys();
                    this.app.settings.shortcuts.set(shortcut, Some(keys));
                    this.type_into(Field::Chord(shortcut), keys.to_string(), cx);
                }));
            let changed = format!("changed-{}", shortcut.id());
            control = control.child(Frame::actions(changed, t!("Changed by you"), [reset]));
        }
        self.row(shortcut.label(), control)
    }
}
