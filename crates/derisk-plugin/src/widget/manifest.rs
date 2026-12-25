//! What a widget plugin's manifest lets it see and show, and how large a
//! card may be.

use tracing::warn;

use super::{
    Card, Inline, Input, MAX_CARDS, MAX_ITEMS, MAX_PARTS, MAX_SPAN, MAX_TEXT, Part, Plugin, View,
};
use crate::plugin::check_actions;

impl Plugin {
    /// Whether it may see `input`.
    #[must_use]
    pub fn reads(&self, input: Input) -> bool {
        self.manifest.inputs.contains(&input)
    }

    /// `view` with only what this plugin may see; everything else empty.
    #[must_use]
    pub fn view(&self, view: &View) -> View {
        let mut out = View::default();
        if self.reads(Input::Clock) {
            out.clock = view.clock;
        }
        if self.reads(Input::Battery) {
            out.battery = view.battery;
        }
        if self.reads(Input::Apps) {
            out.suggested.clone_from(&view.suggested);
        }
        if self.reads(Input::Units) {
            out.failed_units.clone_from(&view.failed_units);
        }
        if self.reads(Input::Registered) {
            out.registered.clone_from(&view.registered);
        }
        out
    }

    /// Whether `card` is one the overview draws: within the size limits,
    /// and every button's actions are JSON objects whose `action` tag the
    /// manifest lists.
    pub fn check(&self, card: &Card) -> std::result::Result<(), String> {
        let long = |s: &str| s.chars().count() > MAX_TEXT;
        let too_long = || format!("text is at most {MAX_TEXT} characters");
        if long(&card.key) {
            return Err(too_long());
        }
        if card.parts.len() > MAX_PARTS {
            return Err(format!("a card has at most {MAX_PARTS} parts"));
        }
        let actions = |actions: &[String]| -> std::result::Result<(), String> {
            if actions.iter().any(|a| long(a)) {
                return Err(too_long());
            }
            check_actions(actions, &self.manifest.actions)
        };
        for part in &card.parts {
            match part {
                Part::Text(text) if long(&text.text) => return Err(too_long()),
                Part::Text(_) => {}
                Part::Progress(progress) => {
                    if progress.label.as_deref().is_some_and(long) {
                        return Err(too_long());
                    }
                }
                Part::Row(items) | Part::Flow(items) => {
                    if items.len() > MAX_ITEMS {
                        return Err(format!("a row has at most {MAX_ITEMS} parts"));
                    }
                    for item in items {
                        match item {
                            Inline::Text(text) if long(&text.text) => return Err(too_long()),
                            Inline::Text(_) => {}
                            Inline::Icon(name) if long(name) => return Err(too_long()),
                            Inline::Icon(_) => {}
                            Inline::Button(button) if long(&button.label) => {
                                return Err(too_long());
                            }
                            Inline::Button(button) => actions(&button.actions)?,
                            Inline::App(app) if long(&app.app) => return Err(too_long()),
                            Inline::App(app) => actions(&app.actions)?,
                        }
                    }
                }
                Part::Grid(grid) => {
                    if !(1..=MAX_SPAN).contains(&grid.columns) {
                        return Err(format!("a grid has 1 to {MAX_SPAN} columns"));
                    }
                    if grid.cells.len() > MAX_ITEMS {
                        return Err(format!("a grid has at most {MAX_ITEMS} cells"));
                    }
                    if grid.cells.iter().any(|c| long(&c.text)) {
                        return Err(too_long());
                    }
                }
                Part::Field(field) => {
                    if !(1..=MAX_SPAN).contains(&field.lines) {
                        return Err(format!("a text field is 1 to {MAX_SPAN} lines"));
                    }
                    if long(&field.id) || long(&field.hint) {
                        return Err(too_long());
                    }
                }
            }
        }
        Ok(())
    }

    /// The cards of an answer that pass [`Plugin::check`], at most
    /// [`MAX_CARDS`]; the rest are logged and dropped.
    pub(super) fn keep(&self, cards: Vec<Card>) -> Vec<Card> {
        if cards.len() > MAX_CARDS {
            warn!(
                plugin = self.name(),
                total = cards.len(),
                "widget plugin returned too many cards"
            );
        }
        cards
            .into_iter()
            .take(MAX_CARDS)
            .filter(|card| match self.check(card) {
                Ok(()) => true,
                Err(reason) => {
                    warn!(
                        plugin = self.name(),
                        key = card.key,
                        "card dropped: {reason}"
                    );
                    false
                }
            })
            .collect()
    }
}
