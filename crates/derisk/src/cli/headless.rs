//! The commands that need no session: `derisk ask` and the walkthrough
//! `derisk demo`.

use std::path::Path;

use derisk_actions::{
    action::Action,
    assistant,
    menu::{Menu, MenuEntry},
    systemd,
    tray::{Pixels, TrayIcon},
};
use derisk_geom::{geom::rect, snap::SnapZone};
use derisk_shell::{
    effects::{Effects, SettingsWatch},
    overview::Battery,
    shell::Shell,
};
use derisk_shell_ui::ui::ShellUi;
use derisk_time::Clock;
use mcsapi_canvas::{Canvas, Input, Order, Pos2, Rect, Vec2};

use super::Result;

pub fn ask(text: &str) -> Result {
    let actions = assistant::interpret(text)?;
    println!("{}", serde_json::to_string_pretty(&actions)?);
    Ok(())
}

pub(super) fn refresh(shell: &mut Shell) {
    shell.clock = Clock::now_local();
    shell.battery = Battery::read(Path::new("/sys/class/power_supply"));
    if let Some(settings) = SettingsWatch::new(derisk_settings_model::default_path()).poll() {
        shell.effects = Effects::from_settings(&settings);
        shell.set_gaps(settings.desktop.gaps);
    }
}

pub fn demo() -> Result {
    let mut shell = Shell::new(rect(0, 0, 1920, 1080), false);
    refresh(&mut shell);
    println!("profile: {:?}", shell.profile().form_factor);

    let (editor, _) = shell.map_window("editor", "notes.md");
    let (term, _) = shell.map_window("terminal", "~/src/derisk");
    let (browser, _) = shell.map_window("browser", "mcsapi on GitHub");
    shell.menus.register(
        editor.get(),
        vec![Menu {
            title: "File".into(),
            entries: vec![
                MenuEntry::item("save", "Save").with_shortcut("Ctrl+S"),
                MenuEntry::Separator,
                MenuEntry::item("quit", "Quit"),
            ],
        }],
    );
    let dot = Pixels::from_rgba(
        2,
        2,
        vec![255, 0, 0, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 255, 0, 255],
    )
    .ok_or("bad pixmap")?;
    shell.tray.insert(TrayIcon {
        id: "network".into(),
        title: "Wi-Fi".into(),
        icon: dot.shape(),
        ..TrayIcon::default()
    });

    println!("\nauto-tiled:");
    print_placements(&shell);

    let frame = shell
        .placements()
        .into_iter()
        .find(|p| p.window == browser)
        .ok_or("browser not visible")?
        .frame;
    let grab = (
        frame.loc.x + frame.size.w / 2,
        frame.loc.y + frame.size.h / 2,
    );
    shell.set_move_modifier(true);
    shell.pointer_down(grab, 0)?;
    shell.pointer_motion((grab.0 - 100, grab.1 + 40));
    let target = shell.pointer_motion((2, 500));
    println!("\nSuper+dragging the browser to the left edge -> {target:?}");
    shell.pointer_up();
    shell.set_move_modifier(false);
    print_placements(&shell);
    if let Some(assist) = shell.snap_assist() {
        println!(
            "snap assist offers {:?} for windows {:?}",
            assist.zone,
            assist
                .candidates
                .iter()
                .map(|w| w.get())
                .collect::<Vec<_>>()
        );
    }
    shell.apply(Action::Snap {
        window: Some(term.get()),
        zone: SnapZone::Right,
    })?;
    println!("\nterminal picked for the other half:");
    print_placements(&shell);

    let request = "open firefox and snap it top left";
    println!("\nassistant: {request:?}");
    let actions = assistant::interpret(request)?;
    let effects = shell.run(actions).into_result()?;
    for effect in &effects {
        println!("  effect: {}", serde_json::to_string(effect)?);
        if let Some(argv) = systemd::effect_argv(effect, 1, None) {
            println!("  via systemd: {}", argv.join(" "));
        }
    }
    let (firefox, _) = shell.map_window("firefox", "New Tab");
    println!(
        "  firefox mapped as window {firefox}: {:?}",
        shell.mode(firefox)
    );

    let mut ui = ShellUi::new(&shell, false);
    print_startup(&ui);

    shell.apply(Action::Overview {
        visible: Some(true),
    })?;
    let input = Input {
        screen: Rect::from_min_size(Pos2::ZERO, Vec2::new(1920.0, 1080.0)),
        ..Input::default()
    };
    let output = Canvas::default().run(input, |canvas| {
        ui.paint_decorations(&canvas.painter(Order::Background), &shell);
        ui.show(canvas, &shell, 5_000);
    });
    println!(
        "\nrendered window borders and top bar: {} shapes",
        output.shapes.len()
    );
    Ok(())
}

/// Prints what the startup animation shows at a few moments.
fn print_startup(ui: &ShellUi) {
    println!("\nstartup animation:");
    for ms in [0, 450, 900, 1250, 1600, 2000, 2200] {
        let f = ui.startup.frame(ms);
        println!(
            "  {ms:>4} ms  {:?}  ring {:.2}  bloom {:.2}  dot {:.2}/{:.2}  bar {:+.1}px  done {}",
            f.reveal, f.sweep, f.bloom, f.flight, f.open, f.bar_offset, f.done
        );
    }
}

fn print_placements(shell: &Shell) {
    for p in shell.placements() {
        let (app, _) = shell.window_label(p.window).unwrap_or_default();
        println!(
            "  {:>2} {:<9} {:>4},{:<4} {:>4}x{:<4} {:?}{}",
            p.window,
            app,
            p.frame.loc.x,
            p.frame.loc.y,
            p.frame.size.w,
            p.frame.size.h,
            p.mode,
            if p.focused { "  (focused)" } else { "" }
        );
    }
}
