//! The state between frames of the window with the tour and the shortcuts.

use derisk_words::t;
use gpui::{
    Context, InteractiveElement as _, IntoElement, ParentElement, Render, Role, ScrollHandle,
    Styled, Window, div, px,
};

use super::{Drawn, Guide, PADDING, Page, Press, parts::Parts};
use crate::{
    bar::look::Look,
    overlay::{Answers, Fit, Overlay, Title},
};
use derisk_gpui_kit::say::Named;

/// The window's root.
pub struct GuideView {
    guide: Option<Guide>,
    pub(super) list: ScrollHandle,
    answers: Answers<(Drawn, Press)>,
}

impl Overlay for GuideView {
    type Ask = Guide;
    /// What it was done to comes first.
    type Reply = (Drawn, Press);

    fn name() -> &'static str {
        "guide"
    }

    fn new(answers: Answers<Self::Reply>, _: &mut Context<Self>) -> Self {
        Self {
            guide: None,
            list: ScrollHandle::new(),
            answers,
        }
    }

    fn show(&mut self, guide: Option<Guide>, _: &mut Window, cx: &mut Context<Self>) {
        self.list.set_offset(gpui::Point::default());
        self.guide = guide;
        cx.notify();
    }
}

impl GuideView {
    /// The title of the window once `drawn` is in it.
    #[must_use]
    pub fn title(drawn: Drawn) -> String {
        Title::of::<Self>(&format!("{} {}", drawn.opening, drawn.step))
    }

    /// What is drawn in the window with this `title`.
    #[must_use]
    pub fn drawn(title: &str) -> Option<Drawn> {
        let (opening, step) = Title::state::<Self>(title)?.split_once(' ')?;
        Some(Drawn {
            opening: opening.parse().ok()?,
            step: step.parse().ok()?,
        })
    }

    /// Tells the session what was pressed.
    pub(super) fn press(&self, press: Press) {
        if let Some(guide) = &self.guide {
            (self.answers)((guide.drawn, press));
        }
    }
}

impl Render for GuideView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = Look::new(true, 0.0, cx);
        let root = Parts::root(&look, cx);
        let Some(guide) = &self.guide else {
            return root;
        };
        let drawn = guide.drawn;
        let (title, page) = match &guide.page {
            Page::Tour(tour) => (tour.title.clone(), Self::tour(tour, drawn, &look, cx)),
            Page::Help(help) => (t!("Keyboard shortcuts").into(), self.help(help, &look, cx)),
        };
        root.child(
            div()
                .id("guide")
                .named(Role::Dialog, title)
                .relative()
                .flex_none()
                .w(px(guide.width - 2.0 * PADDING))
                .child(page)
                .child(Fit::around(PADDING, move || Self::title(drawn))),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_title_says_what_is_drawn() {
        let drawn = Drawn {
            opening: 7,
            step: 2,
        };
        assert_eq!(GuideView::drawn(&GuideView::title(drawn)), Some(drawn));
        assert_eq!(GuideView::drawn(&Title::of::<GuideView>("")), None);
    }
}
