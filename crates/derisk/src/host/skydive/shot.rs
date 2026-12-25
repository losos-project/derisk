//! Screenshots for agents, without Skydive's overlay while it is up.

use std::sync::mpsc;

use image::{RgbaImage, imageops::FilterType};
use mcsapi_compositor::{Capture, Command};

use super::super::Session;
use crate::computer;

/// A screenshot an agent waits for.
pub(in crate::host) struct Shot {
    /// Where its description goes.
    pub(in crate::host) reply: mpsc::Sender<String>,
    /// Whether the picture goes there too.
    pub(in crate::host) inline: bool,
    /// The widest that picture may be.
    pub(in crate::host) fit: Option<u32>,
}

impl Shot {
    /// `capture` as a PNG no wider than asked for: `png`, which is all of
    /// it, when that already is.
    pub(in crate::host) fn fitted(
        &self,
        capture: &Capture,
        png: Vec<u8>,
    ) -> Result<Vec<u8>, String> {
        let Some(width) = self.fit.filter(|&fit| fit > 0 && fit < capture.width) else {
            return Ok(png);
        };
        let height = (capture.height * width / capture.width).max(1);
        let whole = RgbaImage::from_raw(capture.width, capture.height, capture.rgba.clone())
            .ok_or("the screenshot is not whole")?;
        let small = image::imageops::resize(&whole, width, height, FilterType::Triangle);
        computer::png(&Capture {
            width,
            height,
            rgba: small.into_raw(),
        })
    }
}

impl Session {
    /// When screenshots are redacted the accessibility tree is asked for
    /// first, in the same frame, for where the password fields are.
    pub(in crate::host) fn capture(&mut self) -> u64 {
        self.capture_as(false)
    }

    /// Takes `shot`, without the overlay unless asked for it.
    pub(in crate::host) fn skydive_shot(&mut self, shot: Shot, exclude_overlay: Option<bool>) {
        let request = self.capture_as(exclude_overlay.unwrap_or(self.skydive.state.active));
        self.shots.insert(request, shot);
    }

    /// Whether what an agent sees of the screen has its secrets blacked out.
    pub(super) fn redacts(&self) -> bool {
        self.settings.current().privacy.redact_screenshots
    }

    fn capture_as(&mut self, exclude_overlay: bool) -> u64 {
        if self.redacts() {
            self.requests += 1;
            let tree = self.requests;
            self.commands.push(Command::Describe(tree));
            self.redact_trees.insert(tree, tree + 1);
            self.redact_hints.insert(tree + 1, Vec::new());
        }
        self.requests += 1;
        self.commands.push(Command::CaptureWith {
            id: self.requests,
            exclude_overlay,
        });
        self.requests
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;

    use mcsapi_compositor::Capture;

    use super::Shot;

    #[test]
    fn only_a_picture_wider_than_asked_for_is_shrunk() {
        let capture = Capture {
            width: 200,
            height: 100,
            rgba: vec![255; 200 * 100 * 4],
        };
        let shot = |fit| Shot {
            reply: mpsc::channel().0,
            inline: true,
            fit,
        };
        let width = |png: &[u8]| u32::from_be_bytes([png[16], png[17], png[18], png[19]]);
        for whole in [None, Some(200), Some(0)] {
            assert_eq!(shot(whole).fitted(&capture, vec![7]), Ok(vec![7]));
        }
        let small = shot(Some(50)).fitted(&capture, vec![7]).expect("a PNG");
        assert_eq!(width(&small), 50);
    }
}
