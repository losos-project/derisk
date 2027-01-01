//! Root GPUI view and compositor entrypoint for the Enhanced Assistance overlay.

use std::sync::Arc;

use gpui::{
    App, AppContext as _, Bounds, Context, FocusHandle, Focusable, InteractiveElement, IntoElement,
    KeyDownEvent, MouseButton, ParentElement, Render, Styled, Window, WindowBackgroundAppearance,
    WindowBounds, WindowDecorations, WindowOptions, div, point, px, size,
};

use crate::{
    EnhancedAssistanceAction, EnhancedAssistanceUiState, PromptSource, Wire, canvas, drag::Drag,
    pill,
};

/// Topmost GPUI overlay view combining the click-through annotation canvas and
/// the floating interactive control pill.
pub struct EnhancedAssistanceOverlay {
    pub(crate) wire: Arc<dyn Wire>,
    pub(crate) state: EnhancedAssistanceUiState,
    pub(crate) drag: Option<Drag>,
    draft: String,
    focus: FocusHandle,
}

impl EnhancedAssistanceOverlay {
    fn new(wire: Arc<dyn Wire>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let state = wire.state();
        // The compositor says when the keyboard is the pill's.
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        cx.observe_window_activation(window, |_, _, cx| cx.notify())
            .detach();
        let poll = Arc::clone(&wire);
        cx.spawn(async move |this, cx| {
            loop {
                let link = Arc::clone(&poll);
                let fresh = cx
                    .background_executor()
                    .spawn(async move {
                        link.wait();
                        link.state()
                    })
                    .await;
                if this
                    .update(cx, |this, cx| {
                        // What is being dragged is where the hand is.
                        let fresh = EnhancedAssistanceUiState {
                            pill: this.drag.map_or(fresh.pill, |_| this.state.pill),
                            ..fresh
                        };
                        if this.state != fresh {
                            this.state = fresh;
                            cx.notify();
                        }
                    })
                    .is_err()
                {
                    return;
                }
            }
        })
        .detach();
        Self {
            wire,
            state,
            drag: None,
            draft: String::new(),
            focus,
        }
    }

    pub(crate) fn dispatch(&self, action: EnhancedAssistanceAction, cx: &mut Context<Self>) {
        let wire = Arc::clone(&self.wire);
        cx.background_executor()
            .spawn(async move { wire.action(action) })
            .detach();
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, _window: &mut Window, cx: &mut Context<Self>) {
        match event.keystroke.key.as_str() {
            "enter" => {
                let text = self.draft.trim().to_owned();
                if !text.is_empty() {
                    self.draft.clear();
                    self.dispatch(
                        EnhancedAssistanceAction::SubmitPrompt {
                            text,
                            source: PromptSource::Text,
                        },
                        cx,
                    );
                    cx.notify();
                }
            }
            "backspace" => {
                if self.draft.pop().is_some() {
                    cx.notify();
                }
            }
            _ => {
                if let Some(ch) = &event.keystroke.key_char
                    && !event.keystroke.modifiers.control
                    && !event.keystroke.modifiers.alt
                    && !event.keystroke.modifiers.platform
                {
                    self.draft.push_str(ch);
                    cx.notify();
                }
            }
        }
    }
}

impl Focusable for EnhancedAssistanceOverlay {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for EnhancedAssistanceOverlay {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut root = div()
            .size_full()
            .relative()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key_down))
            .on_mouse_move(cx.listener(Self::drag))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::let_go));

        if self.state.active {
            let draft = window.is_window_active().then_some(self.draft.as_str());
            root =
                root.child(canvas::render(&self.state))
                    .child(pill::render(&self.state, draft, cx));
        }
        root
    }
}

/// Entrypoint for `mcsapi_compositor::Compositor::enhanced_assistance_overlay`.
pub fn start(wire: Arc<dyn Wire>) -> impl FnOnce(&mut App) + Send + 'static {
    move |cx: &mut App| {
        let initial = wire.state();
        let (w, h) = initial.output();
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                point(px(0.0), px(0.0)),
                size(px(w.max(320.0)), px(h.max(200.0))),
            ))),
            window_decorations: Some(WindowDecorations::Client),
            window_background: WindowBackgroundAppearance::Transparent,
            ..WindowOptions::default()
        };
        let opened = cx.open_window(options, move |window, cx| {
            cx.new(|cx| EnhancedAssistanceOverlay::new(wire, window, cx))
        });
        cx.spawn(async move |_| {
            if let Err(error) = opened.await {
                tracing::error!(%error, "Enhanced Assistance has no overlay");
            }
        })
        .detach();
    }
}
