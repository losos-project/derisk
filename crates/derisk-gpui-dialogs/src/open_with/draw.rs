//! The apps as they are drawn.

use derisk_dialogs::App;
use derisk_gpui_kit::{Question as Layout, say::Named as _};
use derisk_words::t;
use gpui::{
    Context, Div, InteractiveElement as _, IntoElement, ParentElement as _, Render, Role,
    StatefulInteractiveElement as _, Styled as _, Window, div,
};
use mcsapi_components_gpui::{Button, ButtonVariant, Measure, NativeDialog, ScrollArea, Tokens};

use super::OpenWith;
use crate::told::Told;

impl OpenWith {
    /// How high the list of apps is before it scrolls, in pixels.
    const fn tallest() -> f32 {
        360.0
    }

    fn heading(&self) -> String {
        match self.offer.what() {
            "" => t!("Open with").into(),
            what => t!("Open “%{name}” with", name = what),
        }
    }

    /// An app, which a click picks.
    fn app(&self, app: &App, tokens: &Tokens, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let size = 32.0;
        let icon = self.glyphs.picture(app.icon(), size);
        let icon = icon.unwrap_or_else(|| {
            let plain = "application-x-executable";
            self.glyphs.show(plain, size, tokens.foreground)
        });
        let (hover, id) = (tokens.hover, app.id().to_owned());
        div()
            .id(format!("app-{id}"))
            .named(Role::Button, app.name().to_owned())
            .flex()
            .items_center()
            .gap(Measure::space(12.0))
            .px(Measure::space(12.0))
            .py(Measure::space(8.0))
            .rounded(tokens.radius)
            .cursor_pointer()
            .tab_index(0)
            .hover(move |style| style.bg(hover))
            .focus_visible(move |style| style.bg(hover))
            .child(icon)
            .child(div().min_w_0().truncate().child(app.name().to_owned()))
            .on_click(cx.listener(move |this, _, window, _| this.said.say(id.clone(), window)))
    }

    fn apps(&mut self, tokens: &Tokens, window: &Window, cx: &mut Context<Self>) -> Div {
        let apps = self.offer.apps();
        if apps.is_empty() {
            let nothing = t!("No app here opens this file. The Store may have one.");
            return div().child(Told::text(tokens, "nothing", nothing));
        }
        self.stops.follow(apps.len(), window, cx);
        let rows = apps.iter().enumerate();
        let rows = rows.map(|(index, app)| self.stops.hold(index, self.app(app, tokens, cx)));
        let list = ScrollArea::down("apps")
            .up_to(Self::tallest())
            .track(&self.stops.list);
        let rows: Vec<_> = rows.collect();
        div().flex().flex_col().child(list.children(rows))
    }
}

impl Render for OpenWith {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tokens = Tokens::get(cx);
        let back = if self.offer.apps().is_empty() {
            t!("Close")
        } else {
            t!("Cancel")
        };
        let close = Button::new(back)
            .id("close")
            .variant(ButtonVariant::Outline)
            .on_click(|_, window, _| window.remove_window());
        let content = div()
            .flex()
            .flex_col()
            .gap(Measure::space(16.0))
            .child(Told::title(&tokens, &self.heading()))
            .child(self.apps(&tokens, window, cx))
            .child(Layout::buttons().child(close));
        NativeDialog::frame(window, cx, &self.focus, content, |window, _| {
            window.remove_window();
        })
    }
}
