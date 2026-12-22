use derisk::{
    action::Action,
    animation::StartupFrame,
    geom::rect,
    shell::Shell,
    ui::{ShellUi, to_rect},
};
use derisk_settings::LowPower;
use mcsapi_canvas::{Canvas, Color32, Input, Order, Pos2, Rect, Shape, Vec2};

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
                if f.stroke.color == accent && f.stroke.width == derisk::ui::FOCUS_RING)
        });
        let tracing = shapes.iter().any(|s| {
            matches!(s, Shape::Line { stroke, closed: false, .. }
                if stroke.width == derisk::ui::FOCUS_RING)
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
            assert!(!desk.frame(&shell, 0.0, ms).is_empty());
        }
        shell
            .apply(Action::Overview {
                visible: Some(true),
            })
            .unwrap();
        assert!(!desk.frame(&shell, 0.0, 5000).is_empty());
    }
}

#[test]
fn translucent_panels_report_blur_areas_unless_low_power() {
    let mut shell = Shell::new(rect(0, 0, 1920, 1080), false);
    shell.map_window("editor", "notes.md");
    shell
        .apply(Action::Overview {
            visible: Some(true),
        })
        .unwrap();
    let mut desk = Desk::new(&shell, true);
    desk.frame(&shell, 0.0, 5000);
    let bar = shell.profile().top_bar;
    let areas = desk.blurred();
    assert!(areas.contains(&rect(0, 0, 1920, bar)), "{areas:?}");
    assert!(desk.ui.blur_regions().iter().all(|b| b.strength > 0));

    shell.effects.low_power = LowPower::On;
    desk.frame(&shell, 0.0, 5100);
    assert!(desk.ui.blur_regions().is_empty());

    shell.effects.low_power = LowPower::Off;
    shell.effects.blur = 0;
    desk.frame(&shell, 0.0, 5200);
    assert!(desk.ui.blur_regions().is_empty());
}

#[test]
fn opaque_panels_are_not_blurred() {
    let mut shell = Shell::new(rect(0, 0, 1920, 1080), false);
    shell
        .apply(Action::Overview {
            visible: Some(true),
        })
        .unwrap();
    shell.effects.panels.top_bar = 100;
    let mut desk = Desk::new(&shell, true);
    desk.frame(&shell, 0.0, 5000);
    let bar = shell.profile().top_bar;
    let areas = desk.blurred();
    assert!(!areas.contains(&rect(0, 0, 1920, bar)), "{areas:?}");
}

#[test]
fn low_power_skips_the_startup_animation() {
    let mut shell = Shell::new(rect(0, 0, 1920, 1080), false);
    shell.effects.low_power = LowPower::On;
    let ui = ShellUi::new(&shell, false);
    assert_eq!(ui.startup_frame(0), StartupFrame::DONE);
    shell.effects.low_power = LowPower::Off;
    shell.effects.reduce_motion = true;
    let ui = ShellUi::new(&shell, true);
    assert!(!ui.startup_frame(0).done);
}

#[test]
fn the_keyboard_floats_over_desktop_windows_and_only_the_focused_one_moves() {
    use derisk::{keyboard, shell::KEYBOARD_MAX_WIDTH};
    let mut shell = Shell::new(rect(0, 0, 1920, 1080), false);
    let (a, _) = shell.map_window("files", "Files");
    let (b, _) = shell.map_window("editor", "notes.md");
    shell.apply(Action::Focus { window: b.get() }).unwrap();
    let before = shell.placements();
    assert_eq!(shell.keyboard_area(), None);
    shell.apply(Action::Keyboard { visible: None }).unwrap();
    let area = shell.keyboard_area().unwrap();
    // Capped on a wide screen, centered along the bottom edge.
    assert_eq!(area.size.w, KEYBOARD_MAX_WIDTH);
    assert_eq!(area.size.h, keyboard::HEIGHT);
    assert_eq!(area.loc.x, (1920 - KEYBOARD_MAX_WIDTH) / 2);
    assert_eq!(area.loc.y + area.size.h, 1080);
    let after = shell.placements();
    let frame =
        |ps: &[derisk::shell::WindowPlacement], w| ps.iter().find(|p| p.window == w).unwrap().frame;
    // The unfocused window stays where it was, under the keyboard.
    assert_eq!(frame(&before, a), frame(&after, a));
    // The focused one ends at the keyboard's top edge.
    let focused = frame(&after, b);
    assert_eq!(focused.loc.y, frame(&before, b).loc.y);
    assert_eq!(focused.loc.y + focused.size.h, area.loc.y);
    shell
        .apply(Action::Keyboard {
            visible: Some(false),
        })
        .unwrap();
    assert_eq!(shell.placements(), before);
}

#[test]
fn a_short_window_slides_up_over_the_keyboard_instead_of_shrinking() {
    use derisk::shell::clear_of_keyboard;
    let area = rect(0, 28, 1280, 772);
    let keyboard = rect(160, 552, 960, 248);
    // Too short to lose 150 px: it moves up whole.
    let frame = rect(300, 500, 400, 200);
    assert_eq!(
        clear_of_keyboard(frame, keyboard, area),
        rect(300, 352, 400, 200)
    );
    // Beside the keyboard: untouched.
    let beside = rect(0, 500, 150, 300);
    assert_eq!(clear_of_keyboard(beside, keyboard, area), beside);
    // Taller than the room above the keyboard: pinned to the top and cut.
    let tall = rect(300, 100, 400, 680);
    assert_eq!(
        clear_of_keyboard(tall, keyboard, area),
        rect(300, 100, 400, 452)
    );
}

/// The accent rings drawn around windows in one frame.
fn focus_rings(shell: &Shell) -> Vec<Rect> {
    let mut desk = Desk::new(shell, false);
    let accent = desk.ui.theme.accent;
    let shapes = desk.frame(shell, 0.0, 5000);
    let rings = shapes.iter().filter_map(|shape| match shape {
        Shape::Frame(f) if f.stroke.color == accent && f.stroke.width == derisk::ui::FOCUS_RING => {
            Some(f.rect)
        }
        _ => None,
    });
    rings.collect()
}

#[test]
fn the_focused_window_is_ringed_in_the_accent() {
    let mut shell = Shell::new(rect(0, 0, 1920, 1080), false);
    shell.map_window("files", "Files");
    let (editor, _) = shell.map_window("editor", "Untitled");
    let frame = shell
        .placements()
        .into_iter()
        .find(|p| p.window == editor)
        .unwrap()
        .frame;
    assert_eq!(focus_rings(&shell), vec![to_rect(frame)]);

    // A maximized window meets the screen edges and the top bar: no ring.
    shell
        .apply(Action::ToggleMaximize { window: None })
        .unwrap();
    assert!(focus_rings(&shell).is_empty());
}

#[test]
fn a_newly_focused_windows_ring_traces_itself_in() {
    let mut shell = Shell::new(rect(0, 0, 1280, 800), false);
    shell.map_window("files", "Files");
    shell.map_window("terminal", "Terminal");
    let mut desk = Desk::new(&shell, false);
    // What was focused from the start is ringed whole.
    let shapes = desk.at(&shell, 1.0);
    assert_eq!(desk.ring_drawn(&shapes), (true, true));

    shell.map_window("editor", "Untitled");
    let shapes = desk.at(&shell, 2.0);
    assert_eq!(desk.ring_drawn(&shapes), (false, false));
    let shapes = desk.at(&shell, 2.2);
    assert_eq!(desk.ring_drawn(&shapes), (false, true));
    // 40 frames.
    let shapes = desk.at(&shell, 2.0 + 41.0 / 60.0);
    assert_eq!(desk.ring_drawn(&shapes), (true, true));
}

#[test]
fn the_dot_the_palette_folds_into_rings_the_window() {
    use derisk::animation::DOT;

    let mut shell = Shell::new(rect(0, 0, 1280, 800), false);
    shell.map_window("files", "Files");
    shell.map_window("editor", "notes.md");
    let mut desk = Desk::new(&shell, false);
    desk.at(&shell, 1.0);
    // The palette began to fold at 4.5 s and has, 16 frames later.
    desk.ui.hold_ring(&shell);
    desk.ui.relay_from(4500.0, Pos2::new(640.0, 300.0));

    // The dot flies to the window while its ring waits for it.
    let accent = desk.ui.theme.accent;
    let dot = |shapes: &[Shape]| {
        shapes.iter().any(
            |s| matches!(s, Shape::Disc { fill, radius, .. } if *fill == accent && *radius == DOT / 2.0),
        )
    };
    let shapes = desk.at(&shell, 5.0);
    assert!(dot(&shapes));
    assert_eq!(desk.ring_drawn(&shapes), (false, false));
    // It lands 90 frames after the fold began, and the ring traces in.
    let landed = 4.5 + 1.5;
    let shapes = desk.at(&shell, landed + 0.1);
    assert!(!dot(&shapes));
    assert_eq!(desk.ring_drawn(&shapes), (false, true));
    let shapes = desk.at(&shell, landed + 0.7);
    assert_eq!(desk.ring_drawn(&shapes), (true, true));
}

#[test]
fn the_screen_shuts_into_a_line() {
    let shell = Shell::new(rect(0, 0, 1280, 800), false);
    let mut desk = Desk::new(&shell, false);
    desk.at(&shell, 1.0);
    desk.ui.shut_down();
    desk.at(&shell, 1.1);
    assert!(!desk.ui.has_shut());
    // 10 frames' wait, then 16 to narrow.
    let shapes = desk.at(&shell, 1.1 + 27.0 / 60.0);
    assert!(desk.ui.has_shut());
    let accent = desk.ui.theme.accent;
    let line = shapes
        .iter()
        .find_map(|s| match s {
            Shape::Rect(r) if r.fill == accent => Some(r.rect),
            _ => None,
        })
        .expect("the line");
    assert_eq!(line.size(), Vec2::new(300.0, 4.0));
    assert_eq!(line.center(), Pos2::new(640.0, 400.0));

    desk.ui.open_up();
    let shapes = desk.at(&shell, 2.0);
    assert!(
        !shapes
            .iter()
            .any(|s| matches!(s, Shape::Rect(r) if r.fill == accent && r.rect.height() == 4.0))
    );
}

#[test]
fn an_idle_screen_dims_over_a_second_and_comes_back() {
    let mut shell = Shell::new(rect(0, 0, 1280, 800), false);
    let mut desk = Desk::new(&shell, false);
    let dark = |shapes: &[Shape]| match shapes.last() {
        Some(Shape::Rect(r)) if r.rect == to_rect(rect(0, 0, 1280, 800)) => r.fill.a(),
        _ => 0,
    };
    assert_eq!(dark(&desk.at(&shell, 1.0)), 0);
    shell.dimmed = true;
    desk.at(&shell, 2.0);
    let half = dark(&desk.at(&shell, 2.5));
    assert!((80..100).contains(&half), "{half}");
    assert_eq!(dark(&desk.at(&shell, 3.1)), 170);
    shell.dimmed = false;
    desk.at(&shell, 4.0);
    assert_eq!(dark(&desk.at(&shell, 5.1)), 0);
}

/// All that one frame paints, decorations included.
fn painted(shell: &Shell) -> Vec<Shape> {
    let mut desk = Desk::new(shell, true);
    let mut shapes = desk.decorations(shell);
    shapes.extend(desk.frame(shell, 0.0, 5000));
    shapes
}

#[test]
fn a_machines_window_wears_its_label() {
    use derisk::shell::WindowMachine;
    use derisk_machines::Label;

    let mut shell = Shell::new(rect(0, 0, 1920, 1080), false);
    let (files, _) = shell.map_window("files", "Files");
    let (editor, _) = shell.map_window("editor", "notes.md");
    let blue = derisk::icons::machine_colour(Label::Blue);

    shell
        .set_window_machine(
            editor,
            WindowMachine {
                name: "work".into(),
                label: Label::Blue,
            },
        )
        .unwrap();
    let shapes = painted(&shell);
    assert!(shapes.iter().any(|s| matches!(s, Shape::Frame(f)
        if f.stroke.color == blue && f.stroke.width == derisk::ui::FOCUS_RING)));
    // Focus elsewhere, the machine's window keeps a border in its label all
    // the way round.
    shell
        .apply(Action::Focus {
            window: files.get(),
        })
        .unwrap();
    let shapes = painted(&shell);
    assert!(
        shapes.iter().any(|s| matches!(s, Shape::Frame(f)
        if f.stroke.width == derisk::ui::MACHINE_BORDER && f.stroke.color != Color32::TRANSPARENT))
    );
}
