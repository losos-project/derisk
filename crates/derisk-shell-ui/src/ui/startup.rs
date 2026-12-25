//! The startup animation: which frame of it shows, and painting that.

use mcsapi_canvas::{Painter, Pos2, Rect, Stroke, Theme, Vec2};

use super::ShellUi;
use derisk_motion::{DOT, RING_RADIUS, RING_WIDTH, StartupFrame, arc};

impl ShellUi {
    /// The startup animation's frame `elapsed_ms` after start. Low power mode
    /// skips the animation; reduced motion turns it into a cross-fade.
    #[must_use]
    pub fn startup_frame(&self, elapsed_ms: u32) -> StartupFrame {
        if self.look.low_power {
            StartupFrame::DONE
        } else {
            self.startup.frame(elapsed_ms)
        }
    }

    /// Whether the startup animation had finished by the last
    /// [`ShellUi::show`].
    #[must_use]
    pub fn startup_done(&self) -> bool {
        self.startup_frame(self.startup_ms).done
    }
}

/// Paints one frame of the startup animation over `screen`: the cover with
/// the iris the desktop shows through, the ring, and the dot on its way to
/// `field` (the search button's frame, when the top bar has one).
pub fn paint_startup(
    painter: &Painter,
    screen: Rect,
    frame: StartupFrame,
    theme: &Theme,
    field: Option<Rect>,
) {
    let center = screen.center();
    let corner = screen.size().length() / 2.0;
    let iris = frame.reveal.radius(corner);
    if iris <= 0.0 {
        painter.rect_filled(screen, 0, theme.background);
    } else if iris.is_finite() {
        // Everything outside the iris: a ring out past the corners.
        let outer = corner + 2.0;
        if iris < outer {
            painter.circle_stroke(
                center,
                f32::midpoint(iris, outer),
                Stroke::new(outer - iris, theme.background),
            );
        }
    }
    if frame.cover > 0.0 {
        painter.rect_filled(screen, 0, theme.background.gamma_multiply(frame.cover));
    }
    if frame.sweep > 0.0 {
        // Clockwise from twelve o'clock.
        let steps = 96_u8;
        let sweep = frame.sweep * std::f32::consts::TAU;
        let points: Vec<Pos2> = (0..=steps)
            .map(|i| {
                let a = -std::f32::consts::FRAC_PI_2 + sweep * f32::from(i) / f32::from(steps);
                center + Vec2::new(a.cos(), a.sin()) * RING_RADIUS
            })
            .collect();
        painter.line(points, Stroke::new(RING_WIDTH, theme.accent));
    }
    if frame.bloom > 0.0 {
        painter.circle_stroke(
            center,
            iris,
            Stroke::new(
                RING_WIDTH + 6.0 * frame.bloom,
                theme.accent.gamma_multiply(1.0 - 0.6 * frame.bloom),
            ),
        );
    }
    if frame.open < 1.0 {
        let target = field.map_or(center, |f| f.center());
        let (x, y) = arc(
            (center.x, center.y),
            (target.x, target.y),
            frame.flight,
            -0.18,
        );
        // Landed, it opens into the field's focus outline as it fades.
        let to = field.map_or(Vec2::new(DOT, DOT), |f| f.size() + Vec2::new(6.0, 6.0));
        let size = Vec2::new(DOT, DOT) + (to - Vec2::new(DOT, DOT)) * frame.open;
        painter.rect_filled(
            Rect::from_center_size(Pos2::new(x, y), size * frame.dot_scale),
            DOT,
            theme.accent.gamma_multiply(1.0 - frame.open),
        );
    }
}
