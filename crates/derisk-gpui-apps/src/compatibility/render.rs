//! Drawing the app: the systems and machines beside a page, under the menu.

use derisk_guests::{Guest, GuestModel, State};
use derisk_words::{Words, mark, t};
use gpui::{
    AnyElement, Context, InteractiveElement as _, IntoElement, MouseButton, ParentElement, Render,
    StatefulInteractiveElement as _, Styled, Window, div, px,
};
use mcsapi_components_gpui::Tokens;

use super::Compatibility;
use derisk_gpui_kit::{
    RightClick,
    frame::{Frame, Page as FramePage},
};

impl Render for Compatibility {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let phone = Frame::is_phone(window);
        let machine = self.machine();
        let mut entries: Vec<_> = self
            .systems
            .listed()
            .map(|page| self.entry(page, machine.is_none(), cx))
            .collect();
        entries.extend(self.machine_entries(cx));
        let navigation = Frame::navigation(cx, phone, Words::of(Self::NAME), entries);
        let content = match (&machine, self.systems.shown()) {
            (Some(machine), _) => self.machine_page(machine, phone, cx),
            (None, None) => Self::unavailable(
                phone,
                Words::of(Self::NAME),
                Words::of(Self::NONE).to_owned(),
                cx,
            ),
            (None, Some(page)) => match &page.unavailable {
                Some(why) => Self::unavailable(phone, page.guest.name(), why.clone(), cx),
                None => self.page(page, phone, cx),
            },
        };
        let page = FramePage::new().wide().show(phone, content);
        let body = if phone {
            div().size_full().flex().flex_col()
        } else {
            div().size_full().flex()
        };
        let body = body.child(navigation).child(page);
        let body = div().flex_1().min_h_0().child(body);
        self.root(cx)
            .child(self.menus())
            .child(RightClick::on(body, &self.focus, cx))
            .children(self.right_click.menu())
    }
}

impl Compatibility {
    /// The app's name.
    const NAME: &'static str = mark!("Compatibility");
    /// Why there is no page.
    const NONE: &'static str = mark!("This system has no support for the apps of other systems.");

    /// `page`'s system in the list, with a word for what it is doing. Its
    /// page can only be `open` while no machine's is.
    fn entry(&self, page: &GuestModel, open: bool, cx: &Context<Self>) -> AnyElement {
        let t = Tokens::get(cx);
        // macOS keeps its place in the list while PureDarwin runs there.
        let system = match page.guest {
            Guest::PureDarwin => Guest::MacOs,
            guest => guest,
        };
        let colour = match page.status.state {
            State::Failed => t.destructive,
            _ => t.primary,
        };
        let mark = page.status.state.mark().map(|mark| {
            div()
                .flex_none()
                .text_size(px(12.0))
                .text_color(colour)
                .child(mark)
        });
        Frame::nav_item(cx, system.key(), open && self.systems.is_shown(page))
            .child(self.glyphs.entry(system.symbol(), cx))
            .child(div().flex_1().min_w_0().child(system.name()))
            .children(mark)
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, _, _, cx| this.choose(system, cx)),
            )
            .on_click(cx.listener(move |this, _, _, cx| this.choose(system, cx)))
            .into_any_element()
    }

    fn unavailable(
        phone: bool,
        name: &'static str,
        why: String,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        Frame::unavailable(cx, phone, name, t!("App support is not available"), why)
            .into_any_element()
    }
}
