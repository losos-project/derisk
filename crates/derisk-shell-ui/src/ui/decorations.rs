//! What is painted around each window, under its surface: its shadow and its
//! border.

use mcsapi_canvas::{Color32, Painter, Shadow, Stroke, StrokeKind, Vec2};

use super::{ShellUi, to_rect};
use crate::icons;
use derisk_shell::shell::{Mode, Shell, WindowPlacement};

/// Width of the label-coloured border around a virtual machine's window,
/// in logical pixels: wider than the focus ring, so it still reads as a
/// label with the ring drawn over it.
pub const MACHINE_BORDER: f32 = 3.0;

impl ShellUi {
    /// Paints each window's shadow and border, bottom to top.
    pub fn paint_decorations(&self, painter: &Painter, shell: &Shell) {
        for p in shell.placements() {
            self.paint_decoration(painter, shell, &p);
        }
    }

    /// Paints one window's shadow and border.
    ///
    /// Hosts that interleave decorations with client surfaces (so a window
    /// above covers the border of one below) call this per placement.
    ///
    /// There is no title bar: the client has the whole frame, and the top
    /// bar shows the focused window's title and buttons. So the border is
    /// drawn just outside the frame, where the surface cannot cover it.
    pub fn paint_decoration(&self, painter: &Painter, shell: &Shell, p: &WindowPlacement) {
        if p.mode == Mode::Fullscreen {
            Self::paint_behind(painter, shell, p);
            return;
        }
        // A window that fills the work area needs no border, which would
        // only frame the screen.
        if shell.fills_monitor(p.frame) {
            return;
        }
        let theme = &self.theme;
        let frame = to_rect(p.frame);
        // A soft shadow separates overlapping windows. Client surfaces are
        // drawn square, so the shadow is too.
        if shell.look().shadows {
            let shadow = Shadow {
                offset: Vec2::new(0.0, 6.0),
                blur: if p.focused { 28.0 } else { 16.0 },
                color: Color32::from_black_alpha(if p.focused { 150 } else { 90 }),
            };
            painter.rect(shadow.as_shape(frame, 0));
        }
        // A window from a virtual machine wears its machine's label all the
        // way round, as Qubes draws it, so where a window came from shows
        // even when it is not focused and the top bar names another.
        // Unfocused, the colour fades toward the background.
        let stroke = match shell.window_machine(p.window) {
            Some(machine) => {
                let colour = icons::machine_colour(machine.label);
                Stroke::new(
                    MACHINE_BORDER,
                    if p.focused {
                        colour
                    } else {
                        colour.lerp_to_gamma(theme.background, 0.45)
                    },
                )
            }
            None => Stroke::new(1.0, theme.border),
        };
        painter.rect_stroke(frame, 0, stroke, StrokeKind::Outside);
    }

    /// Paints what shows of a monitor that a window has to itself where its
    /// surface is not: black, in its machine's label if that is around it.
    fn paint_behind(painter: &Painter, shell: &Shell, window: &WindowPlacement) {
        if let Some(machine) = shell.window_machine(window.window)
            && window.client != window.frame
        {
            let colour = icons::machine_colour(machine.label);
            painter.rect_filled(to_rect(window.frame), 0, colour);
        }
        painter.rect_filled(to_rect(window.client), 0, Color32::BLACK);
    }
}
