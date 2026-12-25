//! A looping video, decoded by an ffmpeg child process.

use std::{
    io::Read,
    path::Path,
    process::{Child, Command, Stdio},
    sync::mpsc::{Receiver, TryRecvError, sync_channel},
    time::{Duration, Instant},
};

use derisk_settings_model::{Fit, Rgb};
use mcsapi_canvas::{Painter, TextureHandle};

use super::show_frame;

/// Frames per second a video wallpaper is decoded at. Motion behind
/// windows doesn't need more, and it halves the uploads on a 60 Hz screen.
pub const VIDEO_FPS: u32 = 30;

/// The ffmpeg arguments that decode `path` in a loop as raw RGBA frames of
/// `size`, fitted per `fit` with `bars` around a fitted video.
pub fn ffmpeg_args(
    path: &Path,
    size: [u32; 2],
    fit: Fit,
    bars: Rgb,
) -> impl Iterator<Item = String> + use<> {
    let [w, h] = size;
    let scale = match fit {
        Fit::Stretch => format!("scale={w}:{h}"),
        Fit::Fit => format!(
            "scale={w}:{h}:force_original_aspect_ratio=decrease,\
             pad={w}:{h}:(ow-iw)/2:(oh-ih)/2:color=0x{:02x}{:02x}{:02x}",
            bars.0, bars.1, bars.2
        ),
        // A video tile or a small centered video isn't worth its own
        // compositing; both fill.
        Fit::Fill | Fit::Center | Fit::Tile => {
            format!("scale={w}:{h}:force_original_aspect_ratio=increase,crop={w}:{h}")
        }
    };
    ["-nostdin", "-loglevel", "error", "-stream_loop", "-1", "-i"]
        .into_iter()
        .map(str::to_owned)
        .chain([path.display().to_string()])
        .chain(
            [
                "-an",
                "-sn",
                "-vf",
                &format!("fps={VIDEO_FPS},{scale},setsar=1"),
                "-pix_fmt",
                "rgba",
                "-f",
                "rawvideo",
                "pipe:1",
            ]
            .map(str::to_owned),
        )
}

/// A looping video decoded by ffmpeg.
pub(super) struct Video {
    child: Child,
    frames: Receiver<Vec<u8>>,
    errors: Receiver<String>,
    size: [usize; 2],
    pub(super) texture: Option<TextureHandle>,
    pub(super) next_at: Option<Instant>,
}

impl Video {
    pub(super) fn spawn(path: &Path, size: [u32; 2], fit: Fit, bars: Rgb) -> Result<Self, String> {
        let program = std::env::var_os("DERISK_FFMPEG").unwrap_or_else(|| "ffmpeg".into());
        let mut child = Command::new(&program)
            .args(ffmpeg_args(path, size, fit, bars))
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("{}: {e}", program.to_string_lossy()))?;
        let mut stdout = child.stdout.take().expect("piped stdout");
        let mut stderr = child.stderr.take().expect("piped stderr");
        let frame_len = size[0] as usize * size[1] as usize * 4;
        // One frame in flight: when the painter stops taking frames, the
        // reader blocks here and ffmpeg blocks on the full pipe.
        let (tx, frames) = sync_channel(1);
        std::thread::spawn(move || {
            loop {
                let mut frame = vec![0; frame_len];
                if stdout.read_exact(&mut frame).is_err() || tx.send(frame).is_err() {
                    return;
                }
            }
        });
        let (etx, errors) = sync_channel(1);
        std::thread::spawn(move || {
            let mut text = String::new();
            let _ = stderr.read_to_string(&mut text);
            let _ = etx.send(text);
        });
        Ok(Self {
            child,
            frames,
            errors,
            size: [size[0] as usize, size[1] as usize],
            texture: None,
            next_at: None,
        })
    }

    /// Shows the next frame when it is due. `paused` holds the current one
    /// (but still takes the first, so a paused video isn't blank). Returns
    /// an error once ffmpeg has quit.
    pub(super) fn advance(&mut self, painter: &Painter, paused: bool) -> Option<String> {
        let now = Instant::now();
        let interval = Duration::from_secs(1) / VIDEO_FPS;
        if paused && self.texture.is_some() {
            self.next_at = None;
            return None;
        }
        if self.next_at.is_some_and(|at| now < at) {
            painter.canvas().request_repaint_after(self.next_at? - now);
            return None;
        }
        match self.frames.try_recv() {
            Ok(rgba) => {
                // Decoded opaque, so premultiplying is a no-op.
                show_frame(&mut self.texture, painter.canvas(), self.size, rgba);
                // Keep a steady cadence; after a stall, restart it from now
                // instead of rushing through the backlog.
                let next = self.next_at.map_or(now, |at| at + interval);
                self.next_at = Some(if next + interval < now {
                    now + interval
                } else {
                    next
                });
                None
            }
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(
                self.errors
                    .recv_timeout(Duration::from_millis(200))
                    .ok()
                    .map(|e| e.trim().to_owned())
                    .filter(|e| !e.is_empty())
                    .unwrap_or_else(|| "ffmpeg stopped".to_owned()),
            ),
        }
    }
}

impl Drop for Video {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
