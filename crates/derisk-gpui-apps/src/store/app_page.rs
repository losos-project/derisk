//! One app's page: what it is, what people think of it, what is new in it,
//! and the facts about it.

use derisk_store::{App, category};
use derisk_words::t;
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div};
use mcsapi_components_gpui::{Badge, BadgeVariant, Collapsible, Measure};

use super::Store;
use derisk_gpui_kit::frame::Frame;

impl Store {
    pub(super) fn app_page(&mut self, id: &str, phone: bool, cx: &mut Context<Self>) -> AnyElement {
        let known = self.model.apps().get(id).cloned();
        let (title, by) = match &known {
            Some(app) => (app.component.name.clone(), self.maker(app, cx)),
            None => (id.to_owned(), None),
        };
        let body = match (&self.model.catalog, known) {
            (_, Some(app)) => self.app_sections(&app, phone, cx),
            (None, None) => self.pending(cx),
            (Some(_), None) => Self::message(cx, t!("It is not in the catalogue"), String::new()),
        };
        self.shell_over(phone, title, by, None, body, cx)
    }

    fn app_sections(&mut self, app: &App, phone: bool, cx: &mut Context<Self>) -> AnyElement {
        let id = app.id().to_owned();
        // Reviews are GNOME's, of the apps in remotes' catalogues.
        let listed = app.remote().is_some();
        if listed {
            self.model.ask_reviews(&id);
            self.model.ask_facts(app);
        } else if app.offer().is_some() {
            self.model.ask_more(&id);
        }
        let icon = self.icon(app, if phone { 64.0 } else { 96.0 }, cx);
        let actions = self.actions(&id, cx);
        let top = div()
            .flex_none()
            .flex()
            .gap(Measure::space(16.0))
            .child(icon)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(Measure::space(10.0))
                    .child(app.component.summary.clone())
                    .children(self.choices(&id, cx))
                    .child(actions)
                    .children(self.trial(app))
                    .children(listed.then(|| Self::labels(app))),
            );
        let mut page = Self::scroller(Self::key(&["app", &id]))
            .child(top)
            .children(self.screens(app, phone, cx))
            .children(self.about(app, cx));
        if listed {
            page = page
                .child(Frame::subheading(cx, t!("Ratings and reviews")))
                .child(self.reviews(&id, cx));
        }
        page = page
            .children(Self::whats_new(app, cx))
            .children(self.permissions(app, cx))
            .child(
                Collapsible::new(Self::key(&["facts", &id]), t!("Details"))
                    .child(self.details(&id, app, cx)),
            );
        page.into_any_element()
    }

    /// The categories the app is in, and their sections, each once.
    fn labels(app: &App) -> AnyElement {
        let mut labels: Vec<String> = Vec::new();
        for &kind in &app.categories {
            let sections = category::sections(&app.component, kind);
            let names = sections.map(category::section_name);
            for label in std::iter::once(kind.name().to_owned()).chain(names) {
                if !labels.contains(&label) {
                    labels.push(label);
                }
            }
        }
        let labels = labels
            .into_iter()
            .map(|label| Badge::new(label).variant(BadgeVariant::Secondary));
        let row = div().flex().flex_wrap().gap(Measure::space(6.0));
        row.children(labels).into_any_element()
    }
}
