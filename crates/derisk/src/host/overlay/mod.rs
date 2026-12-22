//! The session's end of a window its GPUI app draws over the desktop.

mod keys;

use std::sync::{Arc, OnceLock};

use derisk_gpui::overlay::{Caller, Overlay, Pace, Server, Start, Title};
use mcsapi_compositor::{
    GpuiPicture, GpuiPictures, Remote,
    smithay_gpui::{Handle, Input, Request},
};

use super::{
    Session,
    chrome_bar::input::{Placed, Pointer, Router, Tell},
};

pub(super) use keys::{Key, pasted};

/// What the session knows of `V`'s window, and how it reaches it.
pub(super) struct Link<V: Overlay> {
    caller: Option<Caller<V::Ask>>,
    remote: Arc<OnceLock<Remote<Session>>>,
    handle: Option<Handle>,
    /// What the app drew last, whatever that was for.
    picture: Option<GpuiPicture>,
    router: Router,
    /// The scale the window was last told to draw at, as bits.
    scaled: Option<u32>,
}

impl<V: Overlay> Default for Link<V> {
    fn default() -> Self {
        Self {
            caller: None,
            remote: Arc::default(),
            handle: None,
            picture: None,
            router: Router::default(),
            scaled: None,
        }
    }
}

impl<V: Overlay> Link<V>
where
    V::Reply: Send,
{
    /// The app's end, to start in the compositor's GPUI app. `answer` runs
    /// in the session when the person did something.
    pub(super) fn app(&mut self, answer: fn(&mut Session, V::Reply)) -> Start {
        let remote = self.remote.clone();
        let (caller, server) = Server::<V>::new(move |reply| {
            if let Some(remote) = remote.get() {
                remote.run(move |session: &mut Session| answer(session, reply));
            }
        });
        self.caller = Some(caller);
        server.start()
    }

    /// Lets the answers reach the session.
    pub(super) fn attach(&self, remote: Remote<Session>) {
        let _ = self.remote.set(remote);
    }

    /// Shows `ask`, or nothing.
    pub(super) fn show(&self, ask: Option<V::Ask>) {
        if let Some(caller) = &self.caller {
            caller.show(ask);
        }
    }

    /// Keeps what the app drew, to paint it.
    pub(super) fn keep(&mut self, pictures: &GpuiPictures) {
        self.handle = Some(pictures.handle.clone());
        let ours = |picture: &&GpuiPicture| Title::state::<V>(&picture.title).is_some();
        self.picture = pictures.windows.iter().find(ours).cloned();
    }

    /// What the app drew last.
    pub(super) fn picture(&self) -> Option<&GpuiPicture> {
        self.picture.as_ref()
    }

    /// Gives the window one input event.
    pub(super) fn input(&self, input: Input) {
        if let (Some(handle), Some(picture)) = (&self.handle, &self.picture) {
            let window = picture.window;
            handle.send(Request::Input { window, input });
        }
    }

    /// Gives the window at `placed` the pointer, and has it draw at `scale`.
    pub(super) fn point(&mut self, scale: f32, placed: Placed, pointer: &Pointer) {
        let Some(handle) = &self.handle else {
            return;
        };
        let window = placed.window;
        if self.scaled.replace(scale.to_bits()) != Some(scale.to_bits()) {
            handle.send(Request::Active {
                window,
                active: true,
            });
            handle.send(Request::Resize {
                window,
                width: placed.rect.width(),
                height: placed.rect.height(),
                scale,
            });
        }
        for tell in self.router.route(&[placed], pointer) {
            if let Tell::Input(window, input) = tell {
                handle.send(Request::Input { window, input });
            }
        }
    }
}

impl Session {
    /// How fast things in the windows move.
    pub(super) fn pace(&self) -> Pace {
        Pace {
            speed: self.ui.motion_speed,
            still: self.ui.startup.reduced_motion,
        }
    }
}
