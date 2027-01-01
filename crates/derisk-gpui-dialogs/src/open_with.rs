//! The apps that open a file or a link.

mod draw;

use std::{io::BufRead, thread};

use async_channel::Receiver;
use derisk_dialogs::{Line as _, Offer};
use derisk_gpui_kit::{
    glyph::Glyphs,
    walk::{Stops, Walk},
};
use derisk_words::t;
use gpui::{Context, FocusHandle, Subscription, Window};
use mcsapi_components_gpui::NativeDialog;
use mcsapi_ui::dialog::ParentWindow;

use crate::Said;

/// What is to be opened, and the apps to choose from.
pub struct OpenWith {
    offer: Offer,
    said: Said<String>,
    focus: FocusHandle,
    glyphs: Glyphs,
    stops: Stops,
    _walk: Subscription,
}

impl OpenWith {
    /// Shows `offer`, and every one that `input` has later in its place,
    /// until the person picks an app or closes it.
    pub(crate) fn shown(offer: Offer, input: impl BufRead + Send + 'static) -> Option<String> {
        let parent: ParentWindow = offer.window().parse().unwrap_or_default();
        let later = Self::later(input);
        let dialog = NativeDialog::new(t!("Open with")).parent(parent);
        Said::in_window(dialog, move |said, window, cx| {
            cx.spawn(async move |this, cx| {
                while let Ok(offer) = later.recv().await {
                    let shown = this.update(cx, |this: &mut Self, cx| this.replace(&offer, cx));
                    if shown.is_err() {
                        return;
                    }
                }
            })
            .detach();
            Self::new(offer, said, window, cx)
        })
    }

    /// The offers in `input`, as they come.
    fn later(input: impl BufRead + Send + 'static) -> Receiver<Offer> {
        let (send, later) = async_channel::unbounded();
        thread::spawn(move || {
            for line in input.lines().map_while(Result::ok) {
                let Ok(offer) = Offer::read(&line) else {
                    continue;
                };
                if send.send_blocking(offer).is_err() {
                    return;
                }
            }
        });
        later
    }

    /// The view that shows `offer` and leaves the app's ID in `said`.
    pub fn new(
        offer: Offer,
        said: Said<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        Self {
            offer,
            said,
            focus: cx.focus_handle(),
            glyphs: Glyphs::default(),
            stops: Stops::default(),
            _walk: Walk::follow(window, cx),
        }
    }

    /// Shows the apps of `offer`: one was added or removed meanwhile.
    pub fn replace(&mut self, offer: &Offer, cx: &mut Context<Self>) {
        self.offer = self.offer.clone().with(offer.apps().iter().cloned());
        cx.notify();
    }
}
