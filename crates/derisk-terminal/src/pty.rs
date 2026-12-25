//! The shell's pty, and the two threads that move bytes through it.
//!
//! `alacritty_terminal` opens the pty and starts the shell as its session
//! leader. Reading and writing are this crate's: a reader thread hands what
//! the shell prints to the window's thread over a bounded channel (when the
//! window falls behind, the reader waits, so the shell does too, rather than
//! output piling up in memory), and a writer thread sends keys back. Both
//! are scoped to [`crate::run`], and both also watch a stop eventfd, so
//! closing the window ends them even while the shell is silent or not
//! reading its input.

mod threads;

pub use threads::{Stop, read, write};

use std::{collections::HashMap, fs::File, io, path::PathBuf};

use alacritty_terminal::{
    event::WindowSize,
    tty::{self, Options, Shell},
};

/// The shell, or the command given with `-e`, on a new pty.
///
/// # Errors
///
/// When the system has no pty left, or the program cannot be started.
pub fn spawn(
    command: Option<Vec<String>>,
    directory: Option<PathBuf>,
    size: WindowSize,
) -> io::Result<tty::Pty> {
    let env = HashMap::from(
        [
            // xterm-256color is in every terminfo database, which a
            // terminal-specific name would not be on a machine this one ssh's
            // into; what it describes is what alacritty_terminal emulates.
            ("TERM", "xterm-256color"),
            ("COLORTERM", "truecolor"),
            ("TERM_PROGRAM", "derisk-terminal"),
        ]
        .map(|(k, v)| (k.to_owned(), v.to_owned())),
    );
    let shell = command.filter(|argv| !argv.is_empty()).map(|mut argv| {
        let program = argv.remove(0);
        Shell::new(program, argv)
    });
    let options = Options {
        shell,
        working_directory: directory,
        drain_on_exit: false,
        env,
    };
    tty::new(&options, size, 0)
}

/// Tells the pty, and so the shell, how big the grid is.
pub fn resize(pty: &File, size: WindowSize) {
    let winsize = rustix::termios::Winsize {
        ws_row: size.num_lines,
        ws_col: size.num_cols,
        ws_xpixel: size.num_cols.saturating_mul(size.cell_width),
        ws_ypixel: size.num_lines.saturating_mul(size.cell_height),
    };
    if let Err(error) = rustix::termios::tcsetwinsize(pty, winsize) {
        tracing::warn!("resizing the pty: {error}");
    }
}

#[cfg(test)]
mod tests {
    use std::{thread, time::Duration};

    use super::*;

    fn size() -> WindowSize {
        WindowSize {
            num_lines: 24,
            num_cols: 80,
            cell_width: 8,
            cell_height: 16,
        }
    }

    #[test]
    fn runs_a_command_and_reads_its_output() {
        let pty = spawn(
            Some(vec![
                "sh".into(),
                "-c".into(),
                "printf hello; stty size".into(),
            ]),
            None,
            size(),
        )
        .expect("a pty");
        let stop = Stop::new().unwrap();
        let (tx, rx) = crossbeam_channel::bounded(4);
        let mut out = Vec::new();
        let (file, stop) = (pty.file(), &stop);
        thread::scope(|s| {
            s.spawn(move || read(file, stop, &tx, || {}));
            while let Ok(chunk) = rx.recv_timeout(Duration::from_secs(10)) {
                out.extend(chunk);
            }
        });
        let out = String::from_utf8_lossy(&out);
        assert!(out.contains("hello"), "{out:?}");
        assert!(out.contains("24 80"), "{out:?}");
    }

    #[test]
    fn stop_ends_both_threads_while_the_shell_is_silent() {
        let pty = spawn(Some(vec!["sleep".into(), "30".into()]), None, size()).expect("a pty");
        let stop = Stop::new().unwrap();
        let (tx, _rx) = crossbeam_channel::bounded(4);
        let (in_tx, in_rx) = crossbeam_channel::bounded::<Vec<u8>>(4);
        let (file, stop) = (pty.file(), &stop);
        thread::scope(|s| {
            s.spawn(move || read(file, stop, &tx, || {}));
            s.spawn(|| write(file, stop, in_rx));
            stop.signal();
            drop(in_tx);
        });
    }
}
