//! The plugins' cards, kept until what a plugin reads changes.

use derisk_plugin::widget::{Card, Plugins, View};

/// What one plugin last showed, and for what.
#[derive(Debug)]
struct Answer {
    /// The view it was rendered for, as the plugin saw it.
    view: View,
    cards: Vec<Card>,
}

/// The overview's cards, kept between frames: each plugin renders again
/// only when a part of the desktop it reads has changed, which for most of
/// them is once a minute at most.
#[derive(Debug, Default)]
pub struct Board {
    answers: Vec<Option<Answer>>,
}

impl Board {
    /// Renders, in parallel, every plugin whose part of `view` changed
    /// since it last rendered.
    pub fn refresh(&mut self, plugins: &Plugins, view: &View) {
        self.answers.resize_with(plugins.len(), || None);
        let seen: Vec<View> = plugins.iter().map(|p| p.view(view)).collect();
        let answers = &self.answers;
        let fresh = plugins.each(
            |i, _| answers[i].as_ref().is_none_or(|a| a.view != seen[i]),
            |plugin| plugins.render(plugin, view),
        );
        for (i, cards) in fresh {
            self.answers[i] = Some(Answer {
                view: seen[i].clone(),
                cards,
            });
        }
    }

    /// The cards, plugin by plugin in load order, each with the index of
    /// the plugin that made it.
    pub fn cards(&self) -> impl Iterator<Item = (usize, &Card)> {
        self.answers.iter().enumerate().flat_map(|(i, answer)| {
            answer
                .iter()
                .flat_map(move |a| a.cards.iter().map(move |card| (i, card)))
        })
    }
}
