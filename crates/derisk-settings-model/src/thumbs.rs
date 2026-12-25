//! Wallpaper thumbnails for the Settings app.
//!
//! Pictures decode with the `image` crate; a video's thumbnail is one frame
//! from a second in, extracted by `ffmpeg` (the same `$DERISK_FFMPEG` the
//! session plays it with); a slideshow folder shows its first picture.

use std::{
    io::Read,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

use crate::candidates::IMAGE_EXTENSIONS;

/// The longest side of a thumbnail, in pixels.
pub const THUMB_SIDE: u32 = 320;

fn is_picture(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| IMAGE_EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
}

/// A thumbnail as RGBA bytes.
#[derive(Clone, Debug)]
pub struct Thumbnail {
    /// Four bytes a pixel, rows from the top.
    pub rgba: Vec<u8>,
    /// Width and height of the thumbnail in pixels.
    pub size: [usize; 2],
    /// Width and height of the source (a video's is the thumbnail's own).
    pub source: [usize; 2],
}

/// A thumbnail of a picture, a video, or a folder's first picture. It
/// decodes, so call it off the UI thread.
#[must_use]
pub fn thumbnail_rgba(path: &Path) -> Option<Thumbnail> {
    if derisk_sys::fs::is_dir(path) {
        let mut pictures: Vec<PathBuf> = derisk_sys::fs::read_dir(path)
            .ok()?
            .flatten()
            .map(|e| e.path())
            .filter(|p| is_picture(p))
            .collect();
        pictures.sort();
        return thumbnail_rgba(pictures.first()?);
    }
    let image = if is_picture(path) {
        // ImageReader::open, through derisk-sys.
        image::ImageReader::new(std::io::BufReader::new(
            derisk_sys::fs::File::open(path).ok()?,
        ))
        .with_guessed_format()
        .ok()?
        .decode()
        .ok()?
    } else {
        image::load_from_memory_with_format(&video_frame(path)?, image::ImageFormat::Png).ok()?
    };
    let source = [image.width() as usize, image.height() as usize];
    let small = image.thumbnail(THUMB_SIDE, THUMB_SIDE).into_rgba8();
    Some(Thumbnail {
        size: [small.width() as usize, small.height() as usize],
        rgba: small.into_raw(),
        source,
    })
}

/// One PNG frame of a video, from a second in (or the first frame of a
/// shorter one).
fn video_frame(path: &Path) -> Option<Vec<u8>> {
    let program = derisk_sys::env::var_os("DERISK_FFMPEG").unwrap_or_else(|| "ffmpeg".into());
    for seek in ["1", "0"] {
        let mut child = Command::new(&program)
            .args(["-nostdin", "-loglevel", "error", "-ss", seek, "-i"])
            .arg(path)
            .args([
                "-frames:v",
                "1",
                "-vf",
                &format!("scale={THUMB_SIDE}:-2"),
                "-f",
                "image2pipe",
                "-vcodec",
                "png",
                "pipe:1",
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;
        let mut png = Vec::new();
        child.stdout.take()?.read_to_end(&mut png).ok()?;
        let _ = child.wait();
        if !png.is_empty() {
            return Some(png);
        }
    }
    None
}
