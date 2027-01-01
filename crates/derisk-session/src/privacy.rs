//! The privacy display, and the face counter it runs.

use std::{
    io::{BufRead as _, BufReader},
    process::{Child, Command as ProcessCommand, Stdio},
    sync::mpsc,
    time::Instant,
};

use derisk_shell::privacy_display::{self, Report as FacesReport};
use tracing::warn;

use super::session::Session;

/// `derisk-faces watch` running for the privacy display, its counts read on
/// a thread of their own into `reports`.
pub(super) struct FacesWatch {
    pub(super) child: Child,
    pub(super) reports: mpsc::Receiver<FacesReport>,
}

impl FacesWatch {
    fn start() -> Option<Self> {
        let [program, command] = privacy_display::HELPER;
        // Beside derisk's own executable first, as derisk-gpui is found, so
        // a session started without the system's PATH still finds it.
        let beside = std::env::current_exe()
            .ok()
            .map(|exe| exe.with_file_name(program))
            .filter(|path| path.is_file());
        let mut child = ProcessCommand::new(beside.as_deref().unwrap_or(program.as_ref()))
            .arg(command)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .spawn()
            .inspect_err(|e| warn!("{program}: {e}: the privacy display cannot see"))
            .ok()?;
        let stdout = child.stdout.take()?;
        // A few counts a second; when the session has not taken the last
        // ones, a newer count replaces nothing and is dropped rather than
        // holding the camera's reader up.
        let (send, reports) = mpsc::sync_channel(8);
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines() {
                let Ok(line) = line else { return };
                if let Some(report) = FacesReport::parse(&line)
                    && let Err(mpsc::TrySendError::Disconnected(_)) = send.try_send(report)
                {
                    return;
                }
            }
        });
        Some(Self { child, reports })
    }

    fn running(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }
}

impl Drop for FacesWatch {
    /// Stopping the helper closes the camera; the reader thread ends at the
    /// end of its output.
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Session {
    /// Runs the privacy display for this frame: starts or stops the face
    /// counter with its conditions, takes its counts, and sets what the
    /// shell covers. Returns whether maximum protection wants the
    /// backlight down.
    pub(super) fn watch_privacy(&mut self) -> bool {
        let now = Instant::now();
        if let Some(watch) = self.faces.as_mut() {
            for report in watch.reports.try_iter() {
                self.privacy_display.report(report, now);
            }
            if !watch.running() {
                self.privacy_display.camera_stopped();
                self.faces = None;
            }
        }
        let locked = self.lock.is_locked();
        let focused = self
            .shell
            .focused()
            .and_then(|w| self.shell.window_label(w))
            .map(|(app, _)| app);
        let stack = self.notifications.stack();
        // The palette lists them too.
        let listed = self.shell.palette_visible() && !stack.is_empty();
        let quiet = self.settings.current().notifications.do_not_disturb;
        let situation = privacy_display::Situation {
            password: locked || !self.polkit.is_empty(),
            // Locked, no app is on screen whatever had the focus.
            focused_app: focused.filter(|_| !locked),
            // From the stack rather than what was drawn, which is a frame
            // behind: a pop-up's first frame is already covered.
            notifications: listed || stack.shown(quiet).next().is_some(),
        };
        let frame =
            self.privacy_display
                .update(&self.settings.current().privacy_display, &situation, now);
        match (frame.camera, self.faces.is_some()) {
            (true, false) => {
                self.faces = FacesWatch::start();
                if self.faces.is_none() {
                    self.privacy_display.camera_stopped();
                }
            }
            (false, true) => self.faces = None,
            _ => {}
        }
        self.shell.privacy_cover = frame.cover;
        frame.dim
    }
}
