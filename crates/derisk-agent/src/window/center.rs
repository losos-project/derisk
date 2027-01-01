//! The middle of the window: the chat or the code, and the pages for
//! projects, routines and artifacts.

use derisk_words::t;
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled as _, div};
use mcsapi_components_gpui::{Badge, BadgeVariant, Measure, ToggleGroup};

use super::{Agent, CenterView, Page};

impl Agent {
    pub(super) fn center(&mut self, cx: &mut Context<Self>) -> AnyElement {
        if self.page == Page::Setup {
            if self.setup.is_none() {
                self.page = Page::NewChat;
            } else {
                return self.setup_page(cx);
            }
        }
        let unsaved = self.code.has_unsaved_changes();
        let toggle = ToggleGroup::new(
            "center-view",
            [t!("Conversation"), t!("Code")],
            Some(usize::from(self.view == CenterView::Code)),
        )
        .on_select(cx.listener(|this, selected: &Option<usize>, _, cx| {
            // A second click on the pressed item unpresses it; the view
            // stays as it was.
            this.view = match selected {
                Some(1) => CenterView::Code,
                Some(_) => CenterView::Chat,
                None => this.view,
            };
            cx.notify();
        }));
        let bar = div()
            .flex()
            .items_center()
            .gap(Measure::space(8.0))
            .child(toggle)
            .children(
                (unsaved && self.view == CenterView::Chat)
                    .then(|| Badge::new(t!("Unsaved code")).variant(BadgeVariant::Secondary)),
            );
        let page = if self.view == CenterView::Code {
            self.code_page(cx)
        } else {
            match self.page.clone() {
                Page::Setup | Page::NewChat => self.new_chat_page(cx),
                Page::Chat(id) => self.chat_page(&id, cx),
                Page::Project(id) => self.project_page(&id, cx),
                Page::Routine(id) => self.routine_page(&id, cx),
                Page::Artifact(id) => self.artifact_page(&id, cx),
            }
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(Measure::space(8.0))
            .child(bar)
            .child(div().flex_1().min_h_0().child(page))
            .into_any_element()
    }
}
