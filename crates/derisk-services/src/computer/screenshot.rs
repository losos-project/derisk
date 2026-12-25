//! Screenshots as files and as text: PNG, where they are kept, and base64.

use std::{
    io::Write as _,
    os::unix::fs::{DirBuilderExt, OpenOptionsExt as _},
    path::{Path, PathBuf},
};

use mcsapi_compositor::Capture;

/// Where screenshots go: `$XDG_RUNTIME_DIR/derisk/screenshots`, private to
/// the user.
#[must_use]
pub fn screenshot_dir() -> Option<PathBuf> {
    std::env::var_os("XDG_RUNTIME_DIR").map(|d| PathBuf::from(d).join("derisk").join("screenshots"))
}

/// Encodes a capture as PNG.
///
/// # Errors
/// When the capture has no pixels, or not as many as its size says.
pub fn png(capture: &Capture) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, capture.width, capture.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
    writer
        .write_image_data(&capture.rgba)
        .map_err(|e| e.to_string())?;
    writer.finish().map_err(|e| e.to_string())?;
    Ok(out)
}

/// Writes `png` as screenshot number `n` in `dir`, readable only by the
/// user, keeping the last few.
///
/// # Errors
/// When `dir` cannot be made or the file cannot be written.
pub fn save_screenshot(dir: &Path, n: u64, png: &[u8]) -> std::io::Result<PathBuf> {
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(dir)?;
    let path = dir.join(format!("screen-{n}.png"));
    // A fresh file every time: O_EXCL also refuses a planted symlink.
    let _ = std::fs::remove_file(&path);
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&path)?;
    file.write_all(png)?;
    if let Some(old) = n.checked_sub(KEEP_SCREENSHOTS) {
        let _ = std::fs::remove_file(dir.join(format!("screen-{old}.png")));
    }
    Ok(path)
}

/// Saves a screenshot the person took (Print) in `dir` as `Screenshot <stamp>.png`,
/// numbering it when two land in the same minute. It is kept until they delete it.
///
/// # Errors
/// When `dir` cannot be made or the file cannot be written.
pub fn save_picture(dir: &Path, stamp: &str, png: &[u8]) -> std::io::Result<PathBuf> {
    std::fs::create_dir_all(dir)?;
    for n in 1u32.. {
        let name = match n {
            1 => format!("Screenshot {stamp}.png"),
            n => format!("Screenshot {stamp} ({n}).png"),
        };
        let path = dir.join(name);
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(mut file) => {
                file.write_all(png)?;
                return Ok(path);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e),
        }
    }
    unreachable!("some number is free")
}

/// Screenshots kept on disk; older ones are removed.
const KEEP_SCREENSHOTS: u64 = 8;

/// Standard base64 with padding.
#[must_use]
pub fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [
            chunk[0],
            chunk.get(1).copied().unwrap_or(0),
            chunk.get(2).copied().unwrap_or(0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(ALPHABET[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_matches_the_rfc_examples() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
    }
}
