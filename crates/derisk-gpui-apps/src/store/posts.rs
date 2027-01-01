//! What a developer posted, on their page.

use derisk_gpui_kit::frame::Frame;
use derisk_store::{Link, Post, When};
use gpui::{
    AnyElement, Context, FontWeight, ImageSource, InteractiveElement as _, IntoElement, ObjectFit,
    ParentElement, StatefulInteractiveElement as _, Styled, StyledImage as _, div, img, px,
};
use mcsapi_components_gpui::{Measure, Tokens};

use super::Store;

impl Store {
    /// The most height of a post's picture.
    const fn tallest() -> f32 {
        220.0
    }

    /// A post, which opens in the browser.
    pub(super) fn post(
        &self,
        at: usize,
        post: &Post,
        now: i64,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (hover, radius) = (Tokens::get(cx).hover, Tokens::get(cx).radius);
        let when = post.time().map(|time| When::ago(now, time));
        let by = [post.place().to_owned(), when.unwrap_or_default()];
        let title = (!post.title().is_empty()).then(|| {
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .child(post.title().to_owned())
        });
        let picture = post.picture();
        let picture = picture.and_then(|address| self.icons.get(&address.to_string()));
        let picture = picture.map(|picture| {
            let size = picture.size(0);
            let wide = f32::from(u16::try_from(size.width.0).unwrap_or(u16::MAX));
            let high = f32::from(u16::try_from(size.height.0).unwrap_or(u16::MAX));
            let height = high.min(Self::tallest());
            img(ImageSource::Render(picture))
                .h(px(height))
                .w(px(wide * height / high.max(1.0)))
                .max_w_full()
                .rounded(radius)
                .object_fit(ObjectFit::Contain)
        });
        let entry = div()
            .id(("post", at))
            .flex_none()
            .flex()
            .flex_col()
            .gap(Measure::space(4.0))
            .p(Measure::space(12.0))
            .rounded(radius)
            .children(title)
            .child(Frame::note(cx, Frame::facts(by)))
            .children((!post.text().is_empty()).then(|| post.text().to_owned()))
            .children(picture);
        let Some(link) = post.link().map(ToString::to_string) else {
            return entry.into_any_element();
        };
        entry
            .cursor_pointer()
            .hover(move |style| style.bg(hover))
            .on_click(move |_, _, _| Link::open(&link))
            .into_any_element()
    }
}
