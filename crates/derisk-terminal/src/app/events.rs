//! winit's events, each handed to the part of the app that answers it.

use std::time::Instant;

use alacritty_terminal::term::TermMode;
use winit::{
    application::ApplicationHandler,
    event::{StartCause, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow},
    window::WindowId,
};

use super::{App, Wake};

impl ApplicationHandler<Wake> for App<'_> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() {
            self.open(event_loop);
        }
    }

    fn new_events(&mut self, _: &ActiveEventLoop, cause: StartCause) {
        // A synchronised update that never ended: draw what there is.
        if let StartCause::ResumeTimeReached { .. } = cause
            && self
                .parser
                .sync_timeout()
                .sync_timeout()
                .is_some_and(|at| at <= Instant::now())
        {
            self.parser.stop_sync(&mut self.term);
            self.handle_events();
            self.redraw();
        }
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, wake: Wake) {
        match wake {
            Wake::Output => self.take_output(),
            Wake::Exited => {
                self.take_output();
                event_loop.exit();
            }
            Wake::Picked(item) => self.picked(&item),
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        event_loop.set_control_flow(match self.parser.sync_timeout().sync_timeout() {
            Some(at) => ControlFlow::WaitUntil(at),
            None => ControlFlow::Wait,
        });
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::RedrawRequested => self.draw(),
            WindowEvent::Resized(_) => self.relayout(),
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                self.scale = scale_factor;
                self.glyphs.resize(self.font_size());
                self.relayout();
            }
            WindowEvent::Focused(focused) => {
                self.focused = focused;
                self.term.is_focused = focused;
                if self.term.mode().contains(TermMode::FOCUS_IN_OUT) {
                    self.send(if focused {
                        b"\x1b[I".to_vec()
                    } else {
                        b"\x1b[O".to_vec()
                    });
                }
                // Settings is used in another window; coming back is when a
                // changed theme is worth looking for.
                if focused {
                    self.follow_theme();
                }
                self.redraw();
            }
            WindowEvent::ModifiersChanged(modifiers) => self.modifiers = modifiers.state(),
            WindowEvent::KeyboardInput { event, .. } => self.key(&event),
            WindowEvent::CursorMoved { position, .. } => self.pointer_moved(position),
            WindowEvent::MouseInput { state, button, .. } => self.mouse_button(state, button),
            WindowEvent::MouseWheel { delta, .. } => self.wheel(delta),
            _ => {}
        }
    }
}
