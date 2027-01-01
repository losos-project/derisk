//! The list of people to log in, when there are several to pick from.

use derisk_nearest::Nearest;
use derisk_words::t;
use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement as _, ParentElement,
    StatefulInteractiveElement as _, Styled, div, prelude::FluentBuilder as _, px,
};
use mcsapi_components_gpui::{ScrollArea, Tokens};

use super::Greeter;

impl Greeter {
    /// How high a row is.
    const ROW: f32 = 52.0;
    /// Between two rows.
    const BETWEEN: f32 = 4.0;
    /// Between the list and the field.
    const UNDER: f32 = 8.0;

    /// Whether the list shows: there is a choice, or someone to go back to.
    pub(super) fn offers_people(&self) -> bool {
        self.users.len() > 1 || self.users.iter().any(|u| u.session.is_some())
    }

    /// One row per person: their initial in a circle, their name, and
    /// whether they are signed in already. It gives way to what is under it
    /// until two rows are left, and scrolls.
    pub(super) fn people(&self, cx: &mut Context<Self>) -> AnyElement {
        let t = Tokens::get(cx);
        let mut list = ScrollArea::down("people")
            .hug()
            .bar_outside(10.0)
            .gap(px(Self::BETWEEN));
        let two: f32 = self.users.len().min(2).nearest();
        let least = two * (Self::ROW + Self::BETWEEN);
        for (index, user) in self.users.iter().enumerate() {
            let picked = self.login.username == user.name;
            let initial: String = user
                .display_name()
                .chars()
                .next()
                .map(|c| c.to_uppercase().collect())
                .unwrap_or_default();
            let mut name = div().min_w_0().flex().flex_col().child(
                div()
                    .truncate()
                    .text_size(px(16.0))
                    .child(user.display_name().to_owned()),
            );
            if user.session.is_some() {
                name = name.child(
                    div()
                        .text_size(px(12.0))
                        .text_color(t.foreground.opacity(0.7))
                        .child(t!("Signed in")),
                );
            }
            list = list.child(
                div()
                    .id(("person", index))
                    .w_full()
                    .flex_none()
                    .h(px(Self::ROW))
                    .px(px(12.0))
                    .flex()
                    .items_center()
                    .gap(px(12.0))
                    .rounded(px(10.0))
                    .when(picked, |row| row.bg(t.foreground.opacity(0.08)))
                    .hover(|row| row.bg(t.foreground.opacity(0.08)))
                    .on_click(cx.listener(move |this, _, window, cx| this.pick(index, window, cx)))
                    .child(
                        div()
                            .flex_none()
                            .size(px(32.0))
                            .rounded_full()
                            .bg(t.primary.opacity(0.45))
                            .flex()
                            .items_center()
                            .justify_center()
                            .font_weight(FontWeight::MEDIUM)
                            .child(initial),
                    )
                    .child(name),
            );
        }
        div()
            .w_full()
            .min_h(px(least + Self::UNDER - Self::BETWEEN))
            .flex()
            .flex_col()
            .pb(px(Self::UNDER))
            .child(list)
            .into_any_element()
    }

    /// Picking someone: back to their session when they have one, else on to
    /// their password.
    fn pick(&mut self, index: usize, window: &mut gpui::Window, cx: &mut Context<Self>) {
        let Some(user) = self.users.get(index) else {
            return;
        };
        self.login.username.clone_from(&user.name);
        if user.session.is_some() {
            self.switch_to(index);
        } else {
            let request = self.login.submit();
            self.send(request, cx);
        }
        self.follow_question(window, cx);
        cx.notify();
    }
}
