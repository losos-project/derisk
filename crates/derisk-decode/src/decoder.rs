//! Both ends: the program that wants a picture, and the process that
//! decodes it.

use std::{
    io::{self, Cursor, Read, Write},
    process::{Command, Stdio},
};

use image::{ImageReader, Limits, RgbImage};

use crate::{Fault, cell::Cell, pixels::Pixels};

/// The process that decodes a picture, one for each.
#[derive(Clone, Copy, Debug)]
pub struct Decoder;

impl Decoder {
    /// The argument that starts this program as the decoder.
    pub const WORD: &str = "decode";

    /// Decodes the PNG, JPEG or WebP file in `bytes`. It waits for the
    /// process, so call it off the UI thread.
    ///
    /// # Errors
    /// When the process cannot run or lock itself in, or when `bytes` are no
    /// picture.
    pub fn decode(bytes: &[u8]) -> Result<RgbImage, Fault> {
        // The running program's own file, even after an update replaced it.
        let mut process = Command::new("/proc/self/exe")
            .arg(Self::WORD)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        // It reads to the end before it answers, so neither waits on the
        // other. One that ended early has closed its side: no picture.
        let sent = process.stdin.take().map(|mut to| to.write_all(bytes));
        let answer = match (sent, process.stdout.take()) {
            (Some(Ok(())), Some(mut from)) => Pixels::read(&mut from),
            _ => Err(Fault::Damaged),
        };
        if answer.is_err() {
            process.kill()?;
        }
        let status = process.wait()?;
        answer.and_then(|picture| status.success().then_some(picture).ok_or(Fault::Damaged))
    }

    /// Is the decoder: reads a file from standard input, locks the process
    /// in, and writes the pixels to standard output.
    ///
    /// # Errors
    /// When the process could not be locked in, or the input is no picture.
    pub fn serve() -> Result<(), Fault> {
        let mut bytes = Vec::new();
        io::stdin().lock().read_to_end(&mut bytes)?;
        Cell::enter()?;
        let mut limits = Limits::default();
        limits.max_image_width = Some(Pixels::LONGEST);
        limits.max_image_height = Some(Pixels::LONGEST);
        let mut reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format()?;
        reader.limits(limits);
        let picture = reader.decode().map_err(|_| Fault::Damaged)?.into_rgb8();
        Ok(Pixels::write(&picture, &mut io::stdout().lock())?)
    }
}
