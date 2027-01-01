//! The derisk core apps in a browser tab, for demos.
//!
//! Files, the Text Editor, the System Monitor and the Calculator are the
//! same GPUI views `derisk-gpui` runs as Wayland clients, compiled to
//! WebAssembly and drawn on a canvas by GPUI's web platform. They read and
//! write through derisk-sys, whose demo system stands in for the machine: a
//! home folder in the page's memory and a `/proc` with a made-up `LosOS`
//! session in it. [`Desktop`] is a small stand-in for the shell around them,
//! because GPUI's web platform has one window: a top bar to open apps from
//! and a clock, and a movable window per app inside it.
//!
//! `scripts/build-web.sh` builds the page; on Linux this crate is empty.

#![cfg(target_family = "wasm")]
#![deny(missing_docs)]

mod apps;
mod bar;
mod chrome;
mod clock;
mod desktop;
mod fonts;
mod hosted;
mod render;

pub use desktop::Desktop;

use gpui::{App, AppContext as _, Application, WindowOptions};
use mcsapi_components_gpui::{Assets, bind_menu_keys, bind_text_input_keys};
use wasm_bindgen::prelude::wasm_bindgen;

/// Starts the desktop on a canvas GPUI adds to the page, and takes away the
/// page's `#loading` note once it runs.
#[wasm_bindgen(start)]
pub fn start() {
    gpui_web::init_logging();
    let platform = std::rc::Rc::new(gpui_web::WebPlatform::new(false));
    Application::with_platform(platform)
        .with_assets(Assets::new())
        .run(|cx: &mut App| {
            fonts::Fonts::install(cx);
            bind_text_input_keys(cx);
            bind_menu_keys(cx);
            let watch = Desktop::install_theme(cx);
            let opening = cx.open_window(WindowOptions::default(), |window, cx| {
                cx.new(|cx| Desktop::new(watch, window, cx))
            });
            cx.spawn(async move |cx| {
                let opened = opening.await;
                let note = web_sys::window()
                    .and_then(|window| window.document())
                    .and_then(|document| document.get_element_by_id("loading"));
                match (opened, note) {
                    (Ok(_), Some(note)) => note.remove(),
                    (Err(error), Some(note)) => {
                        note.set_text_content(Some(&format!("derisk could not start: {error}")));
                    }
                    (_, None) => {}
                }
                cx.update(|cx| cx.activate(true));
            })
            .detach();
        });
}
