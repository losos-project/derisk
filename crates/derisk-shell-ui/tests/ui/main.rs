//! The shell's chrome, painted without a screen.

mod effects;
mod keyboard;
mod ring;

use derisk_actions::action::Action;
use derisk_geom::geom::rect;
use derisk_shell::shell::Shell;
use derisk_shell_ui::ui::{ShellUi, to_rect};
use mcsapi_canvas::{Canvas, Input, Order, Shape};

/// A shell's chrome, painted a frame at a time.
struct Desk {
    canvas: Canvas,
    ui: ShellUi,
}

impl Desk {
    fn new(shell: &Shell, reduced_motion: bool) -> Self {
        Self {
            canvas: Canvas::default(),
            ui: ShellUi::new(shell, reduced_motion),
        }
    }

    /// What a frame paints `secs` into the canvas's time and `ms` into the
    /// session's.
    fn frame(&mut self, shell: &Shell, secs: f64, ms: u32) -> Vec<Shape> {
        let input = Input {
            screen: to_rect(shell.output()),
            time: secs,
            ..Input::default()
        };
        let ui = &mut self.ui;
        let drawn = self.canvas.run(input, |canvas| {
            ui.begin(canvas, shell);
            ui.show(canvas, shell, ms);
            ui.show_last(canvas, shell);
        });
        drawn.shapes.into_iter().map(|shape| shape.what).collect()
    }

    /// The same long after the start.
    fn at(&mut self, shell: &Shell, secs: f64) -> Vec<Shape> {
        self.frame(shell, secs, 60_000)
    }

    /// What is painted under the windows.
    fn decorations(&self, shell: &Shell) -> Vec<Shape> {
        let drawn = self.canvas.run(Input::default(), |canvas| {
            let painter = canvas.painter(Order::Background);
            self.ui.paint_decorations(&painter, shell);
        });
        drawn.shapes.into_iter().map(|shape| shape.what).collect()
    }

    fn blurred(&self) -> Vec<mcsapi::Geometry> {
        self.ui.blur_regions().iter().map(|b| b.area).collect()
    }

    /// Whether the focus ring is drawn whole, and whether it is drawn at all.
    fn ring_drawn(&self, shapes: &[Shape]) -> (bool, bool) {
        let accent = self.ui.theme.accent;
        let whole = shapes.iter().any(|s| {
            matches!(s, Shape::Frame(f)
                if f.stroke.color == accent && f.stroke.width == derisk_shell_ui::ui::FOCUS_RING)
        });
        let tracing = shapes.iter().any(|s| {
            matches!(s, Shape::Line { stroke, closed: false, .. }
                if stroke.width == derisk_shell_ui::ui::FOCUS_RING)
        });
        (whole, whole || tracing)
    }
}

#[test]
fn renders_every_form_factor_with_and_without_overview() {
    for (w, h, touch) in [(1920, 1080, false), (1280, 800, true), (1024, 576, false)] {
        let mut shell = Shell::new(rect(0, 0, w, h), touch);
        shell.map_window("editor", "notes.md");
        shell.map_window("terminal", "sh");
        shell.failed_units = vec!["foo.service".into()];
        let mut desk = Desk::new(&shell, false);
        for ms in [0, 900, 5000] {
            assert_ne!(desk.frame(&shell, 0.0, ms).len(), 0);
        }
        shell
            .apply(Action::Overview {
                visible: Some(true),
            })
            .unwrap();
        assert_ne!(desk.frame(&shell, 0.0, 5000).len(), 0);
    }
}
