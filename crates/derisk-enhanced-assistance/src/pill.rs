//! Floating always-on-top GPUI control pill: Stop, the mode, the prompt and
//! the microphone, or what the agent asks before it goes on.

use derisk_nearest::Nearest;
use derisk_words::t;
use gpui::{
    Context, Div, InteractiveElement, IntoElement, MouseButton, ParentElement, Styled, div,
    prelude::FluentBuilder as _, px,
};

use crate::{
    EnhancedAssistanceAction, EnhancedAssistanceMode, EnhancedAssistanceUiState, Rgba,
    canvas::gpui_rgba, view::EnhancedAssistanceOverlay,
};

/// Renders the interactive floating control pill at `state.pill_rect()`, with
/// the `draft` while the person types one. It can be dragged anywhere.
pub(crate) fn render(
    state: &EnhancedAssistanceUiState,
    draft: Option<&str>,
    cx: &mut Context<EnhancedAssistanceOverlay>,
) -> Div {
    let rect = state.pill_rect();
    let pill = div()
        .absolute()
        .left(px(rect.x.nearest()))
        .top(px(rect.y.nearest()))
        .w(px(rect.w.nearest()))
        .h(px(rect.h.nearest()))
        .px(px(12.0))
        .rounded(px(14.0))
        .bg(gpui_rgba(Rgba::surface()))
        .border_1()
        .border_color(gpui_rgba(Rgba::accent()))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(EnhancedAssistanceOverlay::grab),
        )
        .child(
            div()
                .w(px(8.0))
                .h(px(8.0))
                .rounded_full()
                .bg(gpui_rgba(Rgba::accent())),
        );
    let stop = Button::new(
        t!("Stop"),
        Rgba::new(220, 38, 38, 255),
        EnhancedAssistanceAction::Stop,
    );
    if let Some(what) = &state.review {
        let answer = |allowed| EnhancedAssistanceAction::Review { allowed };
        return pill
            .child(field().child(div().line_clamp(2).child(what.clone())))
            .child(Button::new(t!("Allow"), Button::ON, answer(true)).render(cx))
            .child(Button::new(t!("Skip"), Button::OFF, answer(false)).render(cx))
            .child(stop.render(cx));
    }
    let (mode, other) = match state.mode {
        EnhancedAssistanceMode::Act => (t!("Act"), EnhancedAssistanceMode::Guide),
        EnhancedAssistanceMode::Guide => (t!("Guide"), EnhancedAssistanceMode::Act),
    };
    let (mic, color) = if state.mic_listening {
        (t!("Mic On"), Button::ON)
    } else {
        (t!("Mic"), Button::OFF)
    };
    pill.child(Button::new(mode, Button::OFF, EnhancedAssistanceAction::SetMode(other)).render(cx))
        .child(prompt(state, draft))
        .child(Button::new(mic, color, EnhancedAssistanceAction::ToggleMic).render(cx))
        .child(stop.render(cx))
}

/// Something to press in the pill, and what it does.
struct Button {
    label: &'static str,
    color: Rgba,
    action: EnhancedAssistanceAction,
}

impl Button {
    const ON: Rgba = Rgba::new(14, 165, 233, 240);
    const OFF: Rgba = Rgba::new(30, 41, 59, 240);

    const fn new(label: &'static str, color: Rgba, action: EnhancedAssistanceAction) -> Self {
        Self {
            label,
            color,
            action,
        }
    }

    fn render(self, cx: &mut Context<EnhancedAssistanceOverlay>) -> impl IntoElement {
        let action = self.action;
        div()
            .id(self.label)
            .px(px(12.0))
            .py(px(6.0))
            .rounded(px(8.0))
            .bg(gpui_rgba(self.color))
            .text_color(gpui_rgba(Rgba::text()))
            .text_size(px(12.0))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.dispatch(action.clone(), cx);
                }),
            )
            .child(self.label)
    }
}

fn field() -> Div {
    div()
        .flex_1()
        .min_w_0()
        .overflow_hidden()
        .px(px(8.0))
        .py(px(6.0))
        .rounded(px(8.0))
        .bg(gpui_rgba(Rgba::new(15, 23, 42, 180)))
        .text_color(gpui_rgba(Rgba::text()))
        .text_size(px(13.0))
        .line_height(px(16.0))
}

/// What the person types, or else what the agent says.
fn prompt(state: &EnhancedAssistanceUiState, draft: Option<&str>) -> Div {
    let Some(draft) = draft else {
        return field().child(div().line_clamp(2).child(state.status.clone()));
    };
    // The end of it, where the person types, stays in sight.
    field().flex().justify_end().child(
        div()
            .flex()
            .flex_none()
            .min_w_full()
            .whitespace_nowrap()
            .child(draft.to_owned())
            .child(caret())
            .when(draft.is_empty(), |empty| empty.child(hint(&state.status))),
    )
}

fn caret() -> Div {
    div()
        .flex_none()
        .w(px(1.0))
        .h(px(16.0))
        .bg(gpui_rgba(Rgba::accent()))
}

/// What the agent says, faded, until the person types over it.
fn hint(status: &str) -> Div {
    div().opacity(0.6).child(status.to_owned())
}
