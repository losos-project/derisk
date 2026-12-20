//! Floating always-on-top GPUI control pill (Stop, mode toggle, prompt, mic).

use gpui::{Context, Div, InteractiveElement, MouseButton, ParentElement, Styled, div, px};

use crate::{
    Rgba, SkydiveAction, SkydiveMode, SkydiveUiState, canvas::gpui_rgba, view::SkydiveOverlay,
};

/// Renders the interactive floating control pill at `state.pill_rect()`.
pub(crate) fn render(state: &SkydiveUiState, draft: &str, cx: &mut Context<SkydiveOverlay>) -> Div {
    let rect = state.pill_rect();
    let mode_label = match state.mode {
        SkydiveMode::Act => "Act",
        SkydiveMode::Guide => "Guide",
    };
    let next_mode = match state.mode {
        SkydiveMode::Act => SkydiveMode::Guide,
        SkydiveMode::Guide => SkydiveMode::Act,
    };
    let mic_label = if state.mic_listening { "Mic On" } else { "Mic" };
    let mic_bg = if state.mic_listening {
        Rgba::new(14, 165, 233, 240)
    } else {
        Rgba::new(30, 41, 59, 240)
    };
    let prompt_display = if draft.is_empty() {
        state.status.clone()
    } else {
        draft.to_owned()
    };

    let mode_btn = div()
        .id("skydive-mode")
        .px(px(10.0))
        .py(px(6.0))
        .rounded(px(8.0))
        .bg(gpui_rgba(Rgba::new(30, 41, 59, 240)))
        .text_color(gpui_rgba(Rgba::text()))
        .text_size(px(12.0))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, cx| {
                this.dispatch(SkydiveAction::SetMode(next_mode), cx);
            }),
        )
        .child(mode_label);

    let mic_btn = div()
        .id("skydive-mic")
        .px(px(10.0))
        .py(px(6.0))
        .rounded(px(8.0))
        .bg(gpui_rgba(mic_bg))
        .text_color(gpui_rgba(Rgba::text()))
        .text_size(px(12.0))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                this.dispatch(SkydiveAction::ToggleMic, cx);
            }),
        )
        .child(mic_label);

    let stop_btn = div()
        .id("skydive-stop")
        .px(px(14.0))
        .py(px(6.0))
        .rounded(px(8.0))
        .bg(gpui_rgba(Rgba::new(220, 38, 38, 255)))
        .text_color(gpui_rgba(Rgba::text()))
        .text_size(px(12.0))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                this.dispatch(SkydiveAction::Stop, cx);
            }),
        )
        .child("Stop");

    div()
        .absolute()
        .left(px(rect.x as f32))
        .top(px(rect.y as f32))
        .w(px(rect.w as f32))
        .h(px(rect.h as f32))
        .px(px(12.0))
        .rounded(px(14.0))
        .bg(gpui_rgba(Rgba::surface()))
        .border_1()
        .border_color(gpui_rgba(Rgba::accent()))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .child(
            div()
                .w(px(8.0))
                .h(px(8.0))
                .rounded_full()
                .bg(gpui_rgba(Rgba::accent())),
        )
        .child(mode_btn)
        .child(
            div()
                .flex_1()
                .px(px(8.0))
                .py(px(6.0))
                .rounded(px(8.0))
                .bg(gpui_rgba(Rgba::new(15, 23, 42, 180)))
                .text_color(gpui_rgba(Rgba::text()))
                .text_size(px(13.0))
                .child(prompt_display),
        )
        .child(mic_btn)
        .child(stop_btn)
}
