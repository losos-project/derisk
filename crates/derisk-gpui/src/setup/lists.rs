//! The pages that pick from a list: language, keyboard layout, time zone.

use derisk_install::locale;
use derisk_setup::Step;
use gpui::{Context, Div, ParentElement, Styled, div, px};
use mcsapi_components_gpui::Tokens;

use super::SetupView;
use crate::wizard::{Row, Rows, busy, notice, steps};

impl SetupView {
    /// Brings the current choice of the list at `which` into view the first
    /// time its page shows and whenever its search changes.
    fn bring_into_view(&mut self, which: usize, key: String, row: Option<usize>) {
        let seen = Some((self.state.step, key));
        if self.scrolled == seen {
            return;
        }
        self.scrolled = seen;
        if let Some(row) = row {
            Rows::show(&self.scrolls[which], row);
        }
    }

    pub(super) fn language_page(&mut self, cx: &mut Context<Self>) -> Div {
        let t = Tokens::get(cx);
        if self.state.languages.is_empty() {
            return div().child(notice(
                &t,
                "No languages are installed; English it is.",
                false,
            ));
        }
        let rows = self
            .state
            .languages
            .iter()
            .map(|l| Row::new(l.name.clone(), l.locale.clone()))
            .collect();
        self.bring_into_view(0, String::new(), self.state.language);
        let this = cx.entity().downgrade();
        div().size_full().flex().child(
            Rows::new("languages", rows, self.state.language, &self.scrolls[0])
                .on_pick(move |i, _, cx| {
                    let _ = this.update(cx, |this, cx| {
                        this.state.language = Some(i);
                        cx.notify();
                    });
                })
                .element(cx),
        )
    }

    pub(super) fn keyboard_page(&mut self, cx: &mut Context<Self>) -> Div {
        let t = Tokens::get(cx);
        if self.state.layouts.is_empty() {
            return div().child(notice(
                &t,
                "No keyboard layouts were found; the current one stays.",
                false,
            ));
        }
        let search = self.layout_search.text(cx).to_owned();
        let shown: Vec<usize> = (0..self.state.layouts.len())
            .filter(|&i| {
                let l = &self.state.layouts[i];
                locale::matches(&format!("{} {}", l.description, l.name), &search)
            })
            .collect();
        let selected = self
            .state
            .layout
            .and_then(|l| shown.iter().position(|&i| i == l));
        self.bring_into_view(1, search, selected);
        let rows = shown
            .iter()
            .map(|&i| {
                let l = &self.state.layouts[i];
                Row::new(l.description.clone(), l.name.clone())
            })
            .collect();
        let this = cx.entity().downgrade();
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(self.layout_try.element(&t))
            .child(self.layout_search.element(&t))
            .child(
                Rows::new("layouts", rows, selected, &self.scrolls[1])
                    .on_pick(move |row, _, cx| {
                        let _ = this.update(cx, |this, cx| {
                            let Some(&i) = shown.get(row) else { return };
                            this.state.layout = Some(i);
                            // Live, so "Try it" types in the layout just picked.
                            let name = this.state.layouts[i].name.clone();
                            this.keymap.set(&name);
                            cx.notify();
                        });
                    })
                    .element(cx),
            )
    }

    pub(super) fn zone_page(&mut self, cx: &mut Context<Self>) -> Div {
        let t = Tokens::get(cx);
        let search = self.zone_search.text(cx).to_owned();
        let shown: Vec<usize> = (0..self.state.zones.len())
            .filter(|&i| {
                let z = &self.state.zones[i];
                locale::matches(&format!("{} {z}", locale::time_zone_label(z)), &search)
            })
            .collect();
        let selected = self
            .state
            .zone
            .and_then(|z| shown.iter().position(|&i| i == z));
        self.bring_into_view(2, search, selected);
        let rows = shown
            .iter()
            .map(|&i| {
                let z = &self.state.zones[i];
                Row::new(locale::time_zone_label(z), z.clone())
            })
            .collect();
        let this = cx.entity().downgrade();
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(self.zone_search.element(&t))
            .child(
                Rows::new("zones", rows, selected, &self.scrolls[2])
                    .on_pick(move |row, _, cx| {
                        let _ = this.update(cx, |this, cx| {
                            if let Some(&i) = shown.get(row) {
                                this.state.zone = Some(i);
                            }
                            cx.notify();
                        });
                    })
                    .element(cx),
            )
    }

    pub(super) fn applying_page(&self, cx: &Context<Self>) -> Div {
        let t = Tokens::get(cx);
        let Some(applying) = &self.state.applying else {
            return div().child(busy("Starting…"));
        };
        let mut page = div().flex().flex_col().gap(px(8.0)).child(steps(
            &t,
            applying.tasks.iter().map(|t| t.label),
            applying.current,
            applying.failed,
        ));
        if let Some(error) = &applying.error {
            page = page.child(notice(&t, error.clone(), true));
        }
        if applying.done {
            page = page.child(
                div()
                    .font_weight(gpui::FontWeight::BOLD)
                    .child("All set. Continue to your desktop."),
            );
        }
        debug_assert_eq!(self.state.step, Step::Applying);
        page
    }
}
