//! One frame of the shell's own painting, from the bottom to the top.

use mcsapi::Geometry;
use mcsapi_canvas::{Canvas, Order, Rect, Stroke, StrokeKind};

use super::{ShellUi, startup::paint_startup, to_rect};
use crate::motion;
use derisk_nearest::Nearest;
use derisk_shell::{
    effects::BlurArea,
    shell::{DropTarget, Shell},
};

impl ShellUi {
    /// Starts a frame: takes the look and the theme in, and forgets the last
    /// frame's blurs. Before anything of the chrome is painted.
    pub fn begin(&mut self, canvas: &Canvas, shell: &Shell) {
        self.look = shell.look();
        self.blurs.clear();
        self.startup.reduced_motion = self.reduced_motion || !self.look.animate;
        motion::set_enabled(canvas, !self.startup.reduced_motion);
        motion::set_speed(canvas, self.motion_speed);
    }

    /// Shows what is under the rest of the chrome, above client surfaces.
    ///
    /// `elapsed_ms` is time since the session started (drives the startup
    /// animation).
    pub fn show(&mut self, canvas: &Canvas, shell: &Shell, elapsed_ms: u32) {
        self.startup_clock.set_speed(self.motion_speed);
        self.startup_ms = self.startup_clock.at(f64::from(elapsed_ms)).nearest();
        let frame = self.startup_frame(self.startup_ms);
        self.palette.follow(shell);
        self.relay(canvas, shell);
        if !shell.overview_visible() {
            self.focus_ring(canvas, shell);
        }
        self.drag_preview(canvas, shell);
        self.top_bar(canvas, shell, &frame);
    }

    /// Shows what is over the rest of the chrome: the startup animation, the
    /// dimmed screen of a session nobody uses, and the screen shutting.
    pub fn show_last(&mut self, canvas: &Canvas, shell: &Shell) {
        let frame = self.startup_frame(self.startup_ms);
        if !frame.done {
            let painter = canvas.painter(Order::Foreground);
            // The dot flies to the top bar on the monitor that has it.
            let fields = [self.search_rect]
                .into_iter()
                .chain(std::iter::repeat(None));
            for (monitor, field) in shell.monitors().map(to_rect).zip(fields) {
                let painter = painter.with_clip_rect(monitor);
                paint_startup(&painter, monitor, frame, &self.theme, field);
            }
            canvas.request_repaint();
        }
        self.dim(canvas, shell);
        self.shutter(canvas, shell);
    }

    fn drag_preview(&self, canvas: &Canvas, shell: &Shell) {
        let Some(DropTarget::Snap { preview, .. } | DropTarget::Tile { preview, .. }) =
            shell.drag_target()
        else {
            return;
        };
        let r = to_rect(preview);
        let painter = canvas.painter(Order::Background);
        painter.rect_filled(r, 12, self.theme.accent.gamma_multiply(0.18));
        painter.rect_stroke(
            r,
            12,
            Stroke::new(2.0, self.theme.accent),
            StrokeKind::Inside,
        );
    }

    /// Areas to blur under the translucent panels shown by the last
    /// [`ShellUi::show`], bottom to top. Empty when blur is off.
    #[must_use]
    pub fn blur_regions(&self) -> &[BlurArea] {
        &self.blurs
    }

    /// Records a panel filled with the background at `opacity` so the
    /// compositor blurs behind it. Nothing shows through an opaque or
    /// invisible panel, so those aren't blurred.
    pub fn frost(&mut self, area: Rect, corner_radius: u8, opacity: f32) {
        let opacity = opacity * f32::from(self.theme.background.a()) / 255.0;
        if self.look.blur == 0 || opacity <= 0.0 || opacity >= 1.0 {
            return;
        }
        let [x, y, w, h]: [i32; 4] = [area.min.x, area.min.y, area.width(), area.height()]
            .map(|side| side.round().nearest());
        let area = Geometry::new((x, y).into(), (w, h).into());
        self.blurs.push(BlurArea {
            area,
            corner_radius,
            strength: self.look.blur,
        });
    }
}
