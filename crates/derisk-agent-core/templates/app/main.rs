//! APP_NAME: a window the Agent started. Its stderr shows in the Agent's
//! preview tab, so log there.

use gpui::{
    App, AppContext as _, Bounds, Context, IntoElement, ParentElement as _, Render, Styled as _,
    Window, WindowBounds, WindowOptions, div, px, size,
};
use mcsapi_components_gpui::{Assets, Button, Tokens};
use mcsapi_theme::Theme;

struct Counter {
    clicks: u32,
}

impl Render for Counter {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tokens = Tokens::get(cx);
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(12.0))
            .bg(tokens.background)
            .text_color(tokens.foreground)
            .child("APP_NAME")
            .child(
                Button::new(format!("Clicked {} times", self.clicks)).on_click(cx.listener(
                    |this, _, _, cx| {
                        this.clicks += 1;
                        cx.notify();
                    },
                )),
            )
    }
}

fn main() {
    gpui_platform::application()
        .with_assets(Assets::new())
        .run(|cx: &mut App| {
            // The desktop's colours, fonts and radius come from `Theme`;
            // `derisk-gpui` reads the person's choice from Settings.
            Tokens::from_spec(&Theme::dark()).install(cx);
            let bounds = Bounds::centered(None, size(px(640.0), px(480.0)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                app_id: Some("org.example.APP_NAME".to_owned()),
                ..Default::default()
            };
            let opened = cx.open_window(options, |_, cx| cx.new(|_| Counter { clicks: 0 }));
            cx.spawn(async move |cx| {
                if let Err(error) = opened.await {
                    eprintln!("could not open the window: {error}");
                    cx.update(|cx| cx.quit());
                }
            })
            .detach();
            cx.on_window_closed(|cx, _| cx.quit()).detach();
            cx.activate(true);
        });
}
