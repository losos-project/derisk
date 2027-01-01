//! The Shortcuts page: every rebindable shortcut as a field, by group.

use derisk_settings_model::{Group, Shortcut};
use derisk_words::t;
use gpui::{AnyElement, Context, Div, FontWeight, ParentElement, Styled, div, px};
use mcsapi_components_gpui::{Button, ButtonSize, ButtonVariant, Input, Tokens};

use crate::{SettingsWindow, field::Field};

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
        rows.push(self.note_row(
            cx,
            t!(
                "Write a chord like Super+Shift+M, or a sequence like Super+W Left: press the \
             first chord, then the next key. \"none\" turns one off. The first chord needs \
             Super, Ctrl or Alt, unless it is Print or F1…F12. Super+1…9, Super+arrows, \
             Super+Ctrl+arrows, Alt+Tab and Alt+F4 are fixed."
            ),
        ));
        Self::rows(rows)
    }

    fn shortcut_row(&mut self, shortcut: Shortcut, clash: bool, cx: &mut Context<Self>) -> Div {
        let t = Tokens::get(cx);
        let field = Field::Chord(shortcut);
        let input = self.field(field, cx);
        let typed = self.typed(field, cx);
        let mut control = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.0))
            .child(Input::new(&input).width(if self.phone { 150.0 } else { 200.0 }));
        if !field.valid(&typed) {
            control = control.child(div().text_color(t.primary).child(t!("Not a shortcut")));
        }
        if clash {
            control = control.child(div().text_color(t.primary).child(t!("Clashes")));
        }
        if self.app.settings.shortcuts.get(shortcut) != Some(shortcut.default_keys()) {
            control = control.child(
                Button::new(t!("Reset"))
                    .id(shortcut.id())
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let keys = shortcut.default_keys();
                        this.app.settings.shortcuts.set(shortcut, Some(keys));
                        this.type_into(Field::Chord(shortcut), keys.to_string(), cx);
                    })),
            );
        }
        self.row(shortcut.label(), control)
    }
}
