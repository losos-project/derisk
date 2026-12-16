//! The frame of one page.

use gpui::{
    App, ClickEvent, Div, FontWeight, IntoElement, ParentElement, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};
use mcsapi_components_gpui::{Button, ButtonSize, ButtonVariant, Tokens};

use crate::{frame::Frame, login::Wallpaper, theme::DesktopTheme};

type Handler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// The forward button: Next, Install, Restart.
pub struct Forward {
    label: String,
    enabled: bool,
    destructive: bool,
    on_click: Handler,
}

impl Forward {
    /// A button called `label` that runs `on_click`.
    pub fn new(
        label: impl Into<String>,
        enabled: bool,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            enabled,
            destructive: false,
            on_click: Box::new(on_click),
        }
    }

    /// Draws it in the destructive colour, for what cannot be undone.
    #[must_use]
    pub fn destructive(mut self, destructive: bool) -> Self {
        self.destructive = destructive;
        self
    }
}

/// One page: what the header and footer say, and the body between them.
#[must_use = "turn it into an element with `element`"]
pub struct Card {
    title: String,
    subtitle: String,
    dots: Option<(usize, usize)>,
    back: Option<Handler>,
    forward: Option<Forward>,
}

impl Card {
    /// How wide the card is on a screen wider than a phone.
    const WIDTH: f32 = 600.0;
    /// How tall it is on a screen that has the room.
    const HEIGHT: f32 = 640.0;

    /// A page called `title`, with `subtitle` under it.
    pub fn new(title: impl Into<String>, subtitle: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            subtitle: subtitle.into(),
            dots: None,
            back: None,
            forward: None,
        }
    }

    /// Shows which of `count` pages this is, `index` counting from 0.
    pub fn dots(mut self, index: Option<usize>, count: usize) -> Self {
        self.dots = index.map(|index| (index, count));
        self
    }

    /// Shows Back, running `on_click`.
    pub fn back(mut self, on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.back = Some(Box::new(on_click));
        self
    }

    /// Shows the forward button.
    pub fn forward(mut self, forward: Forward) -> Self {
        self.forward = Some(forward);
        self
    }

    /// The whole screen: the wallpaper, and the card with `body` in it.
    pub fn element(self, body: impl IntoElement, window: &Window, cx: &App) -> Div {
        let t = Tokens::get(cx);
        let size = window.viewport_size();
        let phone = size.width.min(size.height) < px(600.0);
        let screen = Frame::root(cx).relative().items_center().justify_center();
        let screen = match cx.try_global::<DesktopTheme>() {
            Some(theme) => screen.child(Wallpaper::element(&theme.0)),
            None => screen,
        };
        let card = div()
            .flex()
            .flex_col()
            .bg(t.card)
            .p(px(if phone { 16.0 } else { 32.0 }))
            .when(phone, |card| card.size_full())
            .when(!phone, |card| {
                card.w(px(Self::WIDTH))
                    .max_w_full()
                    .h(px(Self::HEIGHT))
                    .max_h_full()
                    .border_1()
                    .border_color(t.border)
                    .rounded(t.card_radius())
            });
        screen.child(
            card.child(self.header(&t, phone))
                .child(
                    div()
                        .flex_1()
                        .min_h_0()
                        .flex()
                        .flex_col()
                        .overflow_hidden()
                        .child(body),
                )
                .child(self.footer(phone)),
        )
    }

    fn header(&self, t: &Tokens, phone: bool) -> Div {
        let mut header = div().flex().flex_col().pb(px(20.0));
        if let Some((index, count)) = self.dots {
            let mut dots = div().flex().gap(px(4.0)).pb(px(16.0));
            for i in 0..count {
                dots = dots.child(
                    div()
                        .h(px(8.0))
                        .w(px(if i == index { 16.0 } else { 8.0 }))
                        .rounded_full()
                        .bg(if i <= index { t.primary } else { t.muted }),
                );
            }
            header = header.child(dots);
        }
        header
            .child(
                div()
                    .text_size(px(if phone { 24.0 } else { 28.0 }))
                    .font_weight(FontWeight::BOLD)
                    .child(self.title.clone()),
            )
            .child(
                div()
                    .pt(px(4.0))
                    .text_color(t.muted_foreground)
                    .child(self.subtitle.clone()),
            )
    }

    fn footer(self, phone: bool) -> Div {
        let size = if phone {
            ButtonSize::Lg
        } else {
            ButtonSize::Default
        };
        let mut footer = div()
            .flex()
            .items_center()
            .justify_between()
            .h(px(if phone { 52.0 } else { 40.0 }))
            .mt(px(16.0));
        footer = match self.back {
            Some(on_click) => footer.child(
                Button::new("Back")
                    .id("wizard-back")
                    .variant(ButtonVariant::Ghost)
                    .size(size)
                    .on_click(on_click),
            ),
            None => footer.child(div()),
        };
        match self.forward {
            Some(forward) => footer.child(
                Button::new(forward.label)
                    .id("wizard-forward")
                    .variant(if forward.destructive {
                        ButtonVariant::Destructive
                    } else {
                        ButtonVariant::Default
                    })
                    .size(size)
                    .enabled(forward.enabled)
                    .on_click(forward.on_click),
            ),
            None => footer,
        }
    }
}
