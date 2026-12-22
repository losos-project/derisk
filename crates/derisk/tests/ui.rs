use derisk::{
    action::Action,
    animation::StartupFrame,
    geom::rect,
    shell::Shell,
    ui::{ShellUi, to_rect},
};
use derisk_settings::LowPower;
use mcsapi_ui::egui;

fn frame(
    ctx: &egui::Context,
    ui: &mut ShellUi,
    shell: &Shell,
    size: (f32, f32),
    events: Vec<egui::Event>,
    ms: u32,
) -> Vec<Action> {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(size.0, size.1),
        )),
        events,
        ..Default::default()
    };
    let mut actions = Vec::new();
    let mut out = ctx.run_ui(input, |root| {
        ui.paint_decorations(root.painter(), shell);
        ui.begin(root.ctx(), shell);
        actions = ui.show(root, shell, ms);
    });
    assert!(!out.shapes.is_empty());
    out.textures_delta.clear();
    actions
}

#[test]
fn renders_every_form_factor_with_and_without_overview() {
    for (w, h, touch) in [(1920, 1080, false), (1280, 800, true), (1024, 576, false)] {
        let mut shell = Shell::new(rect(0, 0, w, h), touch);
        shell.map_window("editor", "notes.md");
        shell.map_window("terminal", "sh");
        shell.failed_units = vec!["foo.service".into()];
        let mut ui = ShellUi::new(&shell, false);
        let ctx = egui::Context::default();
        for ms in [0, 900, 5000] {
            frame(&ctx, &mut ui, &shell, (w as f32, h as f32), vec![], ms);
        }
        shell
            .apply(Action::Overview {
                visible: Some(true),
            })
            .unwrap();
        frame(&ctx, &mut ui, &shell, (w as f32, h as f32), vec![], 5000);
    }
}

#[test]
fn startup_cover_swallows_clicks() {
    let shell = Shell::new(rect(0, 0, 1920, 1080), false);
    let mut ui = ShellUi::new(&shell, false);
    let ctx = egui::Context::default();
    let click = |pressed| egui::Event::PointerButton {
        pos: egui::pos2(14.0, 14.0),
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    };
    frame(&ctx, &mut ui, &shell, (1920.0, 1080.0), vec![], 0);
    let actions = frame(
        &ctx,
        &mut ui,
        &shell,
        (1920.0, 1080.0),
        vec![click(true), click(false)],
        10,
    );
    assert!(actions.is_empty());
}

#[test]
fn overview_button_in_the_top_bar_toggles_the_overview() {
    let shell = Shell::new(rect(0, 0, 1920, 1080), false);
    let mut ui = ShellUi::new(&shell, false);
    let ctx = egui::Context::default();
    let click = |pressed| egui::Event::PointerButton {
        pos: egui::pos2(16.0, 14.0),
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    };
    let size = (1920.0, 1080.0);
    frame(
        &ctx,
        &mut ui,
        &shell,
        size,
        vec![egui::Event::PointerMoved(egui::pos2(16.0, 14.0))],
        5000,
    );
    frame(&ctx, &mut ui, &shell, size, vec![click(true)], 5010);
    let actions = frame(&ctx, &mut ui, &shell, size, vec![click(false)], 5020);
    assert_eq!(actions, vec![Action::Overview { visible: None }]);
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
    let mut ui = ShellUi::new(&shell, true);
    let ctx = egui::Context::default();
    frame(&ctx, &mut ui, &shell, (1920.0, 1080.0), vec![], 5000);
    let bar = shell.profile().top_bar;
    let areas: Vec<_> = ui.blur_regions().iter().map(|b| b.area).collect();
    assert!(areas.contains(&rect(0, 0, 1920, bar)), "{areas:?}");
    assert!(ui.blur_regions().iter().all(|b| b.strength > 0));

    shell.effects.low_power = LowPower::On;
    frame(&ctx, &mut ui, &shell, (1920.0, 1080.0), vec![], 5100);
    assert!(ui.blur_regions().is_empty());

    shell.effects.low_power = LowPower::Off;
    shell.effects.blur = 0;
    frame(&ctx, &mut ui, &shell, (1920.0, 1080.0), vec![], 5200);
    assert!(ui.blur_regions().is_empty());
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
    let mut ui = ShellUi::new(&shell, true);
    let ctx = egui::Context::default();
    frame(&ctx, &mut ui, &shell, (1920.0, 1080.0), vec![], 5000);
    let bar = shell.profile().top_bar;
    let areas: Vec<_> = ui.blur_regions().iter().map(|b| b.area).collect();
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
fn focus_rings(shell: &Shell) -> Vec<egui::Rect> {
    let mut ui = ShellUi::new(shell, false);
    let accent = ui.theme.accent;
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        screen_rect: Some(to_rect(shell.output())),
        ..Default::default()
    };
    let mut out = ctx.run_ui(input, |root| {
        ui.begin(root.ctx(), shell);
        ui.show(root, shell, 5000);
    });
    out.textures_delta.clear();
    out.shapes
        .into_iter()
        .filter_map(|clipped| match clipped.shape {
            egui::Shape::Rect(r)
                if r.stroke.color == accent && r.stroke.width == derisk::ui::FOCUS_RING =>
            {
                Some(r.rect)
            }
            _ => None,
        })
        .collect()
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

/// One frame at `secs` on the context's clock: the actions, and the
/// shapes drawn.
fn timed(
    ctx: &egui::Context,
    ui: &mut ShellUi,
    shell: &Shell,
    events: Vec<egui::Event>,
    secs: f64,
) -> (Vec<Action>, Vec<egui::Shape>) {
    let input = egui::RawInput {
        screen_rect: Some(to_rect(shell.output())),
        time: Some(secs),
        events,
        ..Default::default()
    };
    let mut actions = Vec::new();
    let mut out = ctx.run_ui(input, |root| {
        ui.begin(root.ctx(), shell);
        actions = ui.show(root, shell, 60_000);
    });
    out.textures_delta.clear();
    (actions, out.shapes.into_iter().map(|c| c.shape).collect())
}

/// Whether the focus ring is drawn whole, and whether it is drawn at all.
fn ring_drawn(ui: &ShellUi, shapes: &[egui::Shape]) -> (bool, bool) {
    let accent = ui.theme.accent;
    let whole = shapes.iter().any(|s| {
        matches!(s, egui::Shape::Rect(r)
            if r.stroke.color == accent && r.stroke.width == derisk::ui::FOCUS_RING)
    });
    let tracing = shapes.iter().any(|s| {
        matches!(s, egui::Shape::Path(p)
            if p.stroke.width == derisk::ui::FOCUS_RING && !p.closed)
    });
    (whole, whole || tracing)
}

#[test]
fn a_newly_focused_windows_ring_traces_itself_in() {
    let mut shell = Shell::new(rect(0, 0, 1280, 800), false);
    shell.map_window("files", "Files");
    shell.map_window("terminal", "Terminal");
    let mut ui = ShellUi::new(&shell, false);
    let ctx = egui::Context::default();
    // What was focused from the start is ringed whole.
    let (_, shapes) = timed(&ctx, &mut ui, &shell, vec![], 1.0);
    assert_eq!(ring_drawn(&ui, &shapes), (true, true));

    shell.map_window("editor", "Untitled");
    let (_, shapes) = timed(&ctx, &mut ui, &shell, vec![], 2.0);
    assert_eq!(ring_drawn(&ui, &shapes), (false, false));
    let (_, shapes) = timed(&ctx, &mut ui, &shell, vec![], 2.2);
    assert_eq!(ring_drawn(&ui, &shapes), (false, true));
    // 40 frames.
    let (_, shapes) = timed(&ctx, &mut ui, &shell, vec![], 2.0 + 41.0 / 60.0);
    assert_eq!(ring_drawn(&ui, &shapes), (true, true));
}

#[test]
fn the_dot_the_palette_folds_into_rings_the_window() {
    use derisk::animation::DOT;

    let mut shell = Shell::new(rect(0, 0, 1280, 800), false);
    shell.map_window("files", "Files");
    shell.map_window("editor", "notes.md");
    let mut ui = ShellUi::new(&shell, false);
    let ctx = egui::Context::default();
    timed(&ctx, &mut ui, &shell, vec![], 1.0);
    // The palette began to fold at 4.5 s and has, 16 frames later.
    ui.hold_ring(&shell);
    ui.relay_from(4500.0, egui::pos2(640.0, 300.0));

    // The dot flies to the window while its ring waits for it.
    let accent = ui.theme.accent;
    let dot = |shapes: &[egui::Shape]| {
        shapes.iter().any(
            |s| matches!(s, egui::Shape::Circle(c) if c.fill == accent && c.radius == DOT / 2.0),
        )
    };
    let (_, shapes) = timed(&ctx, &mut ui, &shell, vec![], 5.0);
    assert!(dot(&shapes));
    assert_eq!(ring_drawn(&ui, &shapes), (false, false));
    // It lands 90 frames after the fold began, and the ring traces in.
    let landed = 4.5 + 1.5;
    let (_, shapes) = timed(&ctx, &mut ui, &shell, vec![], landed + 0.1);
    assert!(!dot(&shapes));
    assert_eq!(ring_drawn(&ui, &shapes), (false, true));
    let (_, shapes) = timed(&ctx, &mut ui, &shell, vec![], landed + 0.7);
    assert_eq!(ring_drawn(&ui, &shapes), (true, true));
}

#[test]
fn the_screen_shuts_into_a_line() {
    let shell = Shell::new(rect(0, 0, 1280, 800), false);
    let mut ui = ShellUi::new(&shell, false);
    let ctx = egui::Context::default();
    timed(&ctx, &mut ui, &shell, vec![], 1.0);
    ui.shut_down();
    timed(&ctx, &mut ui, &shell, vec![], 1.1);
    assert!(!ui.has_shut());
    // 10 frames' wait, then 16 to narrow.
    let (_, shapes) = timed(&ctx, &mut ui, &shell, vec![], 1.1 + 27.0 / 60.0);
    assert!(ui.has_shut());
    let accent = ui.theme.accent;
    let line = shapes
        .iter()
        .find_map(|s| match s {
            egui::Shape::Rect(r) if r.fill == accent => Some(r.rect),
            _ => None,
        })
        .expect("the line");
    assert_eq!(line.size(), egui::vec2(300.0, 4.0));
    assert_eq!(line.center(), egui::pos2(640.0, 400.0));

    ui.open_up();
    let (_, shapes) = timed(&ctx, &mut ui, &shell, vec![], 2.0);
    assert!(
        !shapes.iter().any(
            |s| matches!(s, egui::Shape::Rect(r) if r.fill == accent && r.rect.height() == 4.0)
        )
    );
}

/// Every shape one frame drew, decorations included, flattened.
fn all_shapes(shell: &Shell) -> Vec<egui::Shape> {
    fn flatten(shape: egui::Shape, out: &mut Vec<egui::Shape>) {
        match shape {
            egui::Shape::Vec(shapes) => shapes.into_iter().for_each(|s| flatten(s, out)),
            shape => out.push(shape),
        }
    }
    let mut ui = ShellUi::new(shell, true);
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        screen_rect: Some(to_rect(shell.output())),
        ..Default::default()
    };
    let mut out = ctx.run_ui(input, |root| {
        ui.paint_decorations(root.painter(), shell);
        ui.begin(root.ctx(), shell);
        ui.show(root, shell, 5000);
    });
    out.textures_delta.clear();
    let mut shapes = Vec::new();
    for clipped in out.shapes {
        flatten(clipped.shape, &mut shapes);
    }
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
    let before = all_shapes(&shell);
    assert!(
        !before
            .iter()
            .any(|s| matches!(s, egui::Shape::Rect(r) if r.fill == blue))
    );

    shell
        .set_window_machine(
            editor,
            WindowMachine {
                name: "work".into(),
                label: Label::Blue,
            },
        )
        .unwrap();
    let shapes = all_shapes(&shell);
    // The top bar carries a pill in the label, and the ring is drawn in it.
    assert!(
        shapes
            .iter()
            .any(|s| matches!(s, egui::Shape::Rect(r) if r.fill == blue))
    );
    assert!(shapes.iter().any(|s| matches!(s, egui::Shape::Rect(r)
        if r.stroke.color == blue && r.stroke.width == derisk::ui::FOCUS_RING)));
    // Its name, in the pill, leads the title in the top bar.
    let texts = |shapes: &[egui::Shape]| -> Vec<String> {
        shapes
            .iter()
            .filter_map(|s| match s {
                egui::Shape::Text(t) => Some(t.galley.text().to_owned()),
                _ => None,
            })
            .collect()
    };
    let named = texts(&shapes);
    let pill = named.iter().position(|t| t == "work");
    let title = named.iter().position(|t| t == "notes.md");
    assert!(
        pill.is_some_and(|p| title.is_some_and(|t| p < t)),
        "{named:?}"
    );

    // Focus elsewhere, the bar names the other window and has no pill, but
    // the machine's window keeps a border in its label all the way round.
    shell
        .apply(Action::Focus {
            window: files.get(),
        })
        .unwrap();
    let shapes = all_shapes(&shell);
    let named = texts(&shapes);
    assert!(named.iter().any(|t| t == "Files"), "{named:?}");
    assert!(!named.iter().any(|t| t == "work"), "{named:?}");
    assert!(
        !shapes
            .iter()
            .any(|s| matches!(s, egui::Shape::Rect(r) if r.fill == blue))
    );
    assert!(shapes.iter().any(|s| matches!(s, egui::Shape::Rect(r)
        if r.stroke.width == derisk::ui::MACHINE_BORDER && r.stroke.color != egui::Color32::TRANSPARENT)));
}

#[test]
fn the_top_bar_shows_running_machines() {
    use derisk::shell::WindowMachine;
    use derisk_machines::Label;

    let mut shell = Shell::new(rect(0, 0, 1920, 1080), false);
    let purple = derisk::icons::machine_colour(Label::Purple);
    let dots = |shell: &Shell| {
        all_shapes(shell)
            .into_iter()
            .filter(|s| matches!(s, egui::Shape::Circle(c) if c.fill == purple))
            .count()
    };
    assert_eq!(dots(&shell), 0);
    shell.machines = vec![WindowMachine {
        name: "banking".into(),
        label: Label::Purple,
    }];
    assert_eq!(dots(&shell), 1);
}
