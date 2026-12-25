//! A web page, drawn by a Danube child process.

use std::{
    io::{Read, Write},
    process::{Child, ChildStdin, Command, Stdio},
    sync::mpsc::{Receiver, TryRecvError, sync_channel},
    time::Duration,
};

use derisk_nearest::Nearest;
use mcsapi_canvas::{Canvas, Painter, TextureHandle};

use super::show_frame;

/// The most pixels a web page frame has; a bigger screen renders the page
/// at a lower scale and stretches it. 1440p RGBA at 60 fps is already about
/// 900 MB/s through the pipe.
const WEB_MAX_PIXELS: f32 = 2560.0 * 1440.0;

/// The Danube arguments that draw `url` on a `size` (logical pixels)
/// screen at `scale`, the scale lowered so that a frame has at most
/// [`WEB_MAX_PIXELS`].
pub fn danube_args(url: &str, size: [u32; 2], scale: f32) -> impl Iterator<Item = String> + use<> {
    let [w, h] = size.map(|v| v.max(1));
    let [width, height]: [f32; 2] = [w, h].map(Nearest::nearest);
    let most = (WEB_MAX_PIXELS / (width * height)).sqrt();
    let scale = scale.min(most).clamp(0.5, 8.0);
    [
        "--background".to_owned(),
        url.to_owned(),
        "--size".to_owned(),
        format!("{w}x{h}"),
        "--scale".to_owned(),
        format!("{scale:.3}"),
    ]
    .into_iter()
}

/// One frame of Danube's stream: its size, then its pixels.
fn read_frame(stream: &mut impl Read) -> std::io::Result<([usize; 2], Vec<u8>)> {
    let mut header = [0; 8];
    stream.read_exact(&mut header)?;
    let w = u32::from_le_bytes(header[..4].try_into().expect("four bytes")) as usize;
    let h = u32::from_le_bytes(header[4..].try_into().expect("four bytes")) as usize;
    // Danube's sizes are a screen's: anything larger is a broken stream.
    if w == 0 || h == 0 || w > 16384 || h > 16384 {
        return Err(std::io::Error::other(format!("a {w}x{h} frame")));
    }
    let mut pixels = vec![0; w * h * 4];
    stream.read_exact(&mut pixels)?;
    Ok(([w, h], pixels))
}

/// A web page drawn by Danube.
pub(super) struct Page {
    child: Child,
    stdin: ChildStdin,
    frames: Receiver<([usize; 2], Vec<u8>)>,
    errors: Receiver<String>,
    pub(super) texture: Option<TextureHandle>,
    hidden: bool,
}

impl Page {
    pub(super) fn spawn(
        url: &str,
        size: [u32; 2],
        scale: f32,
        canvas: &Canvas,
    ) -> Result<Self, String> {
        let program = std::env::var_os("DERISK_DANUBE").unwrap_or_else(|| "danube".into());
        let mut child = Command::new(&program)
            .args(danube_args(url, size, scale))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("{}: {e}", program.to_string_lossy()))?;
        let stdin = child.stdin.take().expect("piped stdin");
        let mut stdout = child.stdout.take().expect("piped stdout");
        let mut stderr = child.stderr.take().expect("piped stderr");
        // One frame in flight, as for a video; Danube replaces the frames
        // nobody took yet with newer ones.
        let (tx, frames) = sync_channel(1);
        let canvas = canvas.clone();
        std::thread::spawn(move || {
            while let Ok(frame) = read_frame(&mut stdout) {
                if tx.send(frame).is_err() {
                    return;
                }
                canvas.request_repaint();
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
            stdin,
            frames,
            errors,
            texture: None,
            hidden: false,
        })
    }

    /// Takes the newest frame, and tells Danube when the page is hidden or
    /// shown. Returns an error once Danube has quit.
    pub(super) fn advance(&mut self, painter: &Painter, hidden: bool) -> Option<String> {
        if hidden != self.hidden {
            self.hidden = hidden;
            let line: &[u8] = if hidden { b"hide\n" } else { b"show\n" };
            // A Danube that has quit shows up below.
            let _ = self.stdin.write_all(line);
        }
        match self.frames.try_recv() {
            Ok((size, rgba)) => {
                show_frame(&mut self.texture, painter.canvas(), size, rgba);
                None
            }
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(
                self.errors
                    .recv_timeout(Duration::from_millis(200))
                    .ok()
                    .map(|e| last_line(&e))
                    .filter(|e| !e.is_empty())
                    .unwrap_or_else(|| "danube stopped".to_owned()),
            ),
        }
    }
}

impl Drop for Page {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// The last line with something in it: Danube logs as it goes, and says
/// why it stopped last.
fn last_line(text: &str) -> String {
    text.lines()
        .map(str::trim)
        .rfind(|l| !l.is_empty())
        .unwrap_or_default()
        .to_owned()
}
