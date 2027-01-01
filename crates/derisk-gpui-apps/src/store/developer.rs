//! Who makes an app: what they say of themselves, where else they are, and
//! what they posted there.

use derisk_gpui_kit::frame::Frame;
use derisk_store::{Account, Developer, Link, Profile, Service};
use derisk_words::t;
use gpui::{
    AnyElement, Context, Div, ImageSource, IntoElement, ObjectFit, ParentElement,
    StatefulInteractiveElement as _, Styled, StyledImage as _, div, img, px,
};
use mcsapi_components_gpui::Measure;

use super::Store;

impl Store {
    /// The page behind the name of who makes the app with ID `id`.
    pub(super) fn developer_page(
        &mut self,
        id: &str,
        phone: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(app) = self.model.apps().get(id).cloned() else {
            let body = self.pending(cx);
            return self.shell(phone, id.to_owned(), "", None, body, cx);
        };
        self.model.ask_developer(&app);
        self.ask_pictures(id);
        let name = app.component.developer;
        let body = match self.model.developer(id) {
            Some(Developer::Ready(profile)) => self.profile(&name, profile, phone, cx),
            Some(Developer::Nobody) => {
                Self::message(cx, t!("No account of theirs was found"), String::new())
            }
            Some(Developer::Failed(why)) => {
                let title = t!("Their profile could not be read");
                Self::message(cx, title, why.clone())
            }
            Some(Developer::Asked) | None => Self::busy(t!("Reading their profile").to_owned()),
        };
        self.shell(phone, name, "", None, body, cx)
    }

    /// Asks for every picture on the page.
    fn ask_pictures(&mut self, id: &str) {
        let Some(Developer::Ready(profile)) = self.model.developer(id) else {
            return;
        };
        let posts = profile.posts().iter().filter_map(|post| post.picture());
        let all = profile.picture().into_iter().chain(posts);
        let all: Vec<String> = all.map(ToString::to_string).collect();
        for address in all {
            self.model.ask_picture(&address);
        }
    }

    fn profile(
        &self,
        name: &str,
        profile: &Profile,
        phone: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let about = (!profile.about().is_empty()).then(|| profile.about().to_owned());
        let accounts = profile.accounts().iter().enumerate().map(|(at, account)| {
            let mut silent = profile.silent().iter();
            let silent = silent.find(|(other, _)| other.is(account));
            let why = silent.map(|(_, fault)| Developer::why(fault));
            Self::account(at, account, why, cx)
        });
        let accounts: Vec<Div> = accounts.collect();
        let face = self.face(name, profile, if phone { 64.0 } else { 96.0 }, cx);
        let top = div()
            .flex_none()
            .flex()
            .gap(Measure::space(16.0))
            .child(face)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(Measure::space(10.0))
                    .children(about)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(Measure::space(4.0))
                            .children(accounts),
                    ),
            );
        let now = derisk_store::When::now();
        let posts = profile.posts().iter().enumerate();
        let posts: Vec<AnyElement> = posts
            .map(|(at, post)| self.post(at, post, now, cx))
            .collect();
        let mut page = Self::scroller("developer").child(top);
        if !posts.is_empty() {
            page = page.child(Frame::subheading(cx, t!("Posts"))).child(
                div()
                    .flex()
                    .flex_col()
                    .gap(Measure::space(4.0))
                    .children(posts),
            );
        } else if profile.silent().is_empty() {
            page = page.child(Frame::note(cx, t!("No posts of theirs were found.")));
        }
        page.into_any_element()
    }

    /// One of their accounts, which opens in the browser, and why its posts
    /// are not here if they are not.
    fn account(at: usize, account: &Account, why: Option<String>, cx: &Context<Self>) -> Div {
        let label = match account.service() {
            Service::Website => t!("Website").to_owned(),
            _ => account.label().to_owned(),
        };
        let page = account.page().to_string();
        let name = Self::link(cx, ("account", at), account.name().to_owned())
            .truncate()
            .on_click(move |_, _, _| Link::open(&page));
        div()
            .flex()
            .gap(Measure::space(16.0))
            .child(div().w(px(110.0)).flex_none().truncate().child(label))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_wrap()
                    .gap_x(Measure::space(10.0))
                    .child(name)
                    .children(why),
            )
    }

    /// Their picture, or the first letter of their name while there is none.
    fn face(&self, name: &str, profile: &Profile, size: f32, cx: &gpui::App) -> AnyElement {
        let picture = profile.picture();
        let picture = picture.and_then(|address| self.icons.get(&address.to_string()));
        picture.map_or_else(
            || Self::initial(name, size, cx),
            |picture| {
                img(ImageSource::Render(picture))
                    .size(px(size))
                    .flex_none()
                    .rounded(px(size / 5.0))
                    .object_fit(ObjectFit::Cover)
                    .into_any_element()
            },
        )
    }
}
