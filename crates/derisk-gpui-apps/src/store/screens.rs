//! An app's screenshots on its page, one at a time.

use derisk_store::App;
use derisk_words::t;
use gpui::{
    AnyElement, Context, ImageSource, IntoElement, ObjectFit, ParentElement, Styled,
    StyledImage as _, div, img, px,
};
use mcsapi_components_gpui::{Button, ButtonSize, ButtonVariant, Measure, Spinner};

use super::Store;
use derisk_gpui_kit::frame::Frame;

impl Store {
    /// The screenshot shown, with the way to the others under it. The one
    /// after it is asked for too, so that it is there when it is wanted.
    pub(super) fn screens(
        &mut self,
        app: &App,
        phone: bool,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let all = &app.component.screenshots;
        let at = self.screen.min(all.len().checked_sub(1)?);
        for address in all.iter().skip(at).take(2) {
            self.model.ask_screenshot(app, address);
        }
        let shown = match self.icons.get(&all[at]) {
            Some(picture) => img(ImageSource::Render(picture))
                .size_full()
                .object_fit(ObjectFit::Contain)
                .into_any_element(),
            None if self.icons.failed(&all[at]) => {
                Frame::note(cx, t!("It could not be loaded.")).into_any_element()
            }
            None => Spinner::new().into_any_element(),
        };
        let stage = div()
            .h(px(if phone { 220.0 } else { 290.0 }))
            .flex()
            .items_center()
            .justify_center()
            .child(shown);
        let turn = |cx: &mut Context<Self>, label: &'static str, to: Option<usize>| {
            Button::new(label)
                .id(Self::key(&["screen", label]))
                .size(ButtonSize::Sm)
                .variant(ButtonVariant::Outline)
                .enabled(to.is_some())
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.screen = to.unwrap_or_default();
                    cx.notify();
                }))
        };
        let others = (all.len() > 1).then(|| {
            div()
                .flex()
                .items_center()
                .justify_center()
                .gap(Measure::space(12.0))
                .child(turn(cx, t!("Previous"), at.checked_sub(1)))
                .child(t!("%{at} of %{count}", at = at + 1, count = all.len()))
                .child(turn(
                    cx,
                    t!("Next"),
                    Some(at + 1).filter(|to| *to < all.len()),
                ))
        });
        let screens = Frame::group().child(stage).children(others);
        Some(screens.into_any_element())
    }
}
