//! The Wayland clipboard, over the connection winit opened.
//!
//! smithay-clipboard reads winit's `wl_display` through a raw pointer, on a
//! thread of its own, for as long as it lives. A window does not promise to
//! keep that connection open, and winit's `run_app` drops the event loop
//! before it returns. [`Clipboard`] holds winit's counted handle to it.

#![deny(missing_docs, unsafe_op_in_unsafe_fn)]

use std::io::Result;

use raw_window_handle::{HasDisplayHandle, RawDisplayHandle};
use winit::event_loop::OwnedDisplayHandle;

/// The clipboard and the primary selection of a Wayland session.
pub struct Clipboard {
    // Dropped first: that ends its thread and waits for it.
    inner: smithay_clipboard::Clipboard,
    /// Keeps the connection open until the thread is gone.
    _display: OwnedDisplayHandle,
}

impl Clipboard {
    /// The clipboard of the session `display` is connected to, or `None`
    /// when that is not a Wayland one.
    #[must_use]
    pub fn new(display: OwnedDisplayHandle) -> Option<Self> {
        let RawDisplayHandle::Wayland(handle) = display.display_handle().ok()?.as_raw() else {
            return None;
        };
        // SAFETY: the pointer is the live connection's `wl_display`, and
        // `display`, kept beside the clipboard and dropped after it, keeps
        // the connection open.
        let inner = unsafe { smithay_clipboard::Clipboard::new(handle.display.as_ptr()) };
        Some(Self {
            inner,
            _display: display,
        })
    }

    /// The clipboard's text.
    ///
    /// # Errors
    ///
    /// When there is none, or the app that has it does not give it.
    pub fn load(&self) -> Result<String> {
        self.inner.load()
    }

    /// The primary selection's text.
    ///
    /// # Errors
    ///
    /// When there is none, or the app that has it does not give it.
    pub fn load_primary(&self) -> Result<String> {
        self.inner.load_primary()
    }

    /// Puts `text` on the clipboard.
    pub fn store(&self, text: String) {
        self.inner.store(text);
    }

    /// Makes `text` the primary selection.
    pub fn store_primary(&self, text: String) {
        self.inner.store_primary(text);
    }
}
