//! `derisk-faces`: how many faces the camera sees, for the privacy display.
//!
//! ```text
//! derisk-faces watch [--device /dev/videoN] [--fps N] [--confidence N]
//! derisk-faces count <picture.ppm> [--confidence N]
//! ```
//!
//! `watch` opens the first camera (or `--device`) at 320×240, the smallest
//! size most webcams offer, and prints `faces N` for every frame it
//! searches, a few a second. The session starts it only while one of the
//! privacy display's conditions holds and stops it as soon as none does, so
//! the camera (and its light) is on only then. Frames stay in this process's
//! memory, one at a time, and are never written anywhere; only the count
//! leaves it. It prints `camera none` and exits when there is no camera to
//! open, and exits when the session stops reading.
//!
//! `count` prints the faces in a binary PPM picture, for trying the detector
//! without a camera.

mod camera;
mod picture;

use std::process::ExitCode;

/// Below this the detector's guesses are mostly shadows and posters.
const CONFIDENCE: u8 = 70;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("watch") => camera::watch(&args[1..]),
        Some("count") => picture::count(&args[1..]),
        _ => Err("usage: derisk-faces watch [--device PATH] [--fps N] [--confidence N]\n       derisk-faces count PICTURE.ppm [--confidence N]".into()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("derisk-faces: {error}");
            ExitCode::FAILURE
        }
    }
}

/// The value after `flag` in `args`, parsed.
fn option<T: std::str::FromStr>(args: &[String], flag: &str) -> Result<Option<T>, String> {
    match args.iter().position(|a| a == flag) {
        None => Ok(None),
        Some(i) => args
            .get(i + 1)
            .and_then(|v| v.parse().ok())
            .map(Some)
            .ok_or_else(|| format!("{flag} needs a value")),
    }
}
