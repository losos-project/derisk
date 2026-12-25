//! The plugins' cards, as their window takes them.

use derisk_gpui_shell::{
    overlay::Pace,
    widgets::{Board, Card, Inline, Part, Text, Tone},
};
use derisk_motion::f;
use derisk_plugin::widget;
use derisk_shell::{shell::Shell, widgets};

use super::Layer;
use crate::icons::Icons;

/// What the cards are made of.
struct Maker<'a> {
    shell: &'a Shell,
    icons: &'a mut Icons,
}

impl Layer {
    /// Brings the cards up to date. Returns how many there are.
    pub(super) fn refresh(&mut self, shell: &Shell) -> usize {
        self.board
            .refresh(widgets::plugins(), &widgets::view(shell));
        self.board.cards().count()
    }

    /// Says what to draw when that changed: the cards in a column of `size`,
    /// each rising at its time after the opening.
    pub(super) fn ask(
        &mut self,
        shell: &Shell,
        icons: &mut Icons,
        size: (f32, f32),
        rises: &[f32],
        pace: Pace,
    ) {
        let mut maker = Maker { shell, icons };
        let names: Vec<&str> = widgets::plugins()
            .iter()
            .map(derisk_plugin::Plugin::name)
            .collect();
        let cards = self.board.cards().enumerate();
        let cards = cards.map(|(index, (plugin, card))| Card {
            key: format!("{} {}", names[plugin], card.key),
            risen: rises.get(index).map_or(0.0, |at| at + f(30)),
            parts: card.parts.iter().map(|part| maker.part(part)).collect(),
        });
        let board = Some(Board {
            size,
            pace,
            opening: self.opening,
            blur: self.blur,
            cards: cards.collect(),
        });
        if self.shown != board {
            self.link.show(board.clone());
            self.shown = board;
        }
    }

    /// Shows nothing more.
    pub(super) fn close(&mut self) {
        if self.shown.take().is_some() {
            self.opening += 1;
            self.typing = false;
            self.link.show(None);
        }
    }
}

impl Maker<'_> {
    fn part(&mut self, part: &widget::Part) -> Part {
        match part {
            widget::Part::Text(text) => Part::Text(Self::text(text)),
            widget::Part::Progress(bar) => Part::Progress(bar.value, bar.label.clone()),
            widget::Part::Row(items) => Part::Row(self.items(items)),
            widget::Part::Flow(items) => Part::Flow(self.items(items)),
            widget::Part::Grid(grid) => {
                let cells = grid.cells.iter().map(Self::text).collect();
                Part::Grid(grid.columns.into(), cells)
            }
            widget::Part::Field(field) => Part::Field {
                id: field.id.clone(),
                hint: field.hint.clone(),
                lines: field.lines.max(1).into(),
            },
        }
    }

    fn text(text: &widget::Text) -> Text {
        Text {
            text: text.text.clone(),
            tone: match text.tone {
                widget::Tone::Normal => Tone::Normal,
                widget::Tone::Dim => Tone::Dim,
                widget::Tone::Accent => Tone::Accent,
                widget::Tone::Danger => Tone::Danger,
            },
            display: text.emphasis == widget::Emphasis::Display,
            strong: text.emphasis == widget::Emphasis::Strong,
        }
    }

    fn items(&mut self, items: &[widget::Inline]) -> Vec<Inline> {
        let items = items.iter().map(|item| match item {
            widget::Inline::Text(text) => Inline::Text(Self::text(text)),
            widget::Inline::Icon(name) => Inline::Icon(name.clone()),
            widget::Inline::Button(button) => {
                Inline::Button(button.label.clone(), button.actions.clone())
            }
            // By its icon and name, never its desktop file ID.
            widget::Inline::App(app) => {
                let look = self.shell.apps.look(&app.app);
                let icon = self.icons.app(self.shell, &app.app, look.glyph);
                Inline::App(icon, look.name.into_owned(), app.actions.clone())
            }
        });
        items.collect()
    }
}

#[cfg(test)]
mod tests {
    use derisk_actions::action::Action;
    use mcsapi::Geometry;

    use super::*;

    #[test]
    fn the_cards_say_what_is_wrong_and_what_a_program_registered() {
        let screen = Geometry::from_size((1920, 1080).into());
        let mut shell = Shell::new(screen, false);
        shell.failed_units = vec!["foo.service".into()];
        let weather = serde_json::json!({
            "id": "weather", "title": "Weather",
            "rows": [{"type": "text", "text": "18 °C, clear"}],
        });
        let weather = serde_json::from_value(weather).expect("a widget");
        shell.widgets.register(weather, None).expect("registered");
        let mut layer = Layer::default();
        assert!(layer.refresh(&shell) > 4);
        let pace = Pace {
            speed: 1.0,
            still: true,
        };
        layer.ask(&shell, &mut Icons::default(), (320.0, 900.0), &[], pace);
        let board = layer.shown.expect("cards");
        let drawn = format!("{board:?}");
        let wanted = [
            "Suggested",
            "Services",
            "foo.service",
            "Notes",
            "18 °C, clear",
        ];
        for text in wanted {
            assert!(drawn.contains(text), "{text} is not in {drawn}");
        }
        let parts = board.cards.iter().flat_map(|card| &card.parts);
        let asked = parts.filter_map(|part| match part {
            Part::Row(items) | Part::Flow(items) => Some(items),
            _ => None,
        });
        let restart = asked.flatten().find_map(|item| match item {
            Inline::Button(label, asked) if label == "Restart" => Layer::action(&asked[0]),
            _ => None,
        });
        let unit = "foo.service".into();
        assert_eq!(restart, Some(Action::RestartUnit { unit }));
    }
}
