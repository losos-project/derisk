//! The portal's file picker: Files, for an app that opens or saves files.
//!
//! The portal runs `derisk-gpui choose` and writes a [`Request`] to its
//! standard input, a line of JSON. It answers with an [`Answer`] on standard
//! output, and with its exit status: 0 picked, 1 cancelled.

use std::io;

use derisk_file_choice::{Answer, Request};
use derisk_gpui_apps::files::{Files, Picked};
use derisk_gpui_kit::launch;
use gpui::{AppContext as _, WindowKind};

use crate::Program;

/// Shows the picker for the request in `input` until the person picks or
/// cancels.
///
/// # Errors
/// When `input` holds no request.
pub fn choose(input: &mut impl io::BufRead) -> io::Result<Option<Answer>> {
    let mut line = String::new();
    input.read_line(&mut line)?;
    let request = Request::read(&line)?;
    let picked = Picked::default();
    let answer = picked.clone();
    // A window of Files, smaller than its usual one, over the app's.
    let files = Program::Files;
    let (width, height) = files.size();
    let size = (width.min(920.0), height.min(620.0));
    launch(files.id(), files.title(), size, move |mut options, cx| {
        options.kind = WindowKind::Dialog;
        cx.open_window(options, |window, cx| {
            cx.new(|cx| Files::choosing(request, picked, window, cx))
        })
        .map(drop)
    });
    Ok(answer.take())
}
