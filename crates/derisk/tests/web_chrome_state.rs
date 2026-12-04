//! The agent socket's `state` carries what egui's top bar reads, for the
//! webview top bar (`--chrome web`).

use derisk::{
    geom::rect,
    ipc,
    shell::Shell,
    tray::{Pixmap, TrayItem},
};

#[test]
fn state_carries_the_top_bars_tray_attention_and_kept_awake() {
    let mut shell = Shell::new(rect(0, 0, 1920, 1080), false);
    let icon = Pixmap::from_rgba(2, 1, vec![255, 0, 0, 255, 0, 255, 0, 128]).unwrap();
    shell
        .tray
        .insert("org.example.tray", "Example", &icon, Vec::new(), [255, 255, 255]);
    let (window, _) = shell.map_window("editor", "notes");
    // A focused window stops asking for attention, so focus another.
    let (_other, _) = shell.map_window("terminal", "shell");
    shell.set_attention(window, true).unwrap();
    shell.kept_awake = true;

    let state = ipc::state(&shell);

    // Tray: same items, same order, icons as PNG data URLs.
    let items: Vec<&TrayItem> = shell.tray.items().collect();
    assert_eq!(state.tray_items.len(), items.len());
    assert_eq!(state.tray_items[0].id, items[0].id);
    assert_eq!(state.tray_items[0].title, items[0].title);
    assert_eq!(state.tray, vec![items[0].title.clone()]);
    let url = &state.tray_items[0].icon;
    assert!(url.starts_with("data:image/png;base64,iVBOR"), "{url}");

    // Attention: the windows egui rings.
    let wanting: Vec<u64> = shell.wanting_attention().map(|w| w.get()).collect();
    assert_eq!(
        state.attention.iter().map(|a| a.window).collect::<Vec<_>>(),
        wanting
    );
    assert_eq!(state.attention[0].title, "notes");

    assert_eq!(state.kept_awake, shell.kept_awake);

    // No conversation yet, and the focused window is not a machine's.
    assert!(state.agent_turns.is_empty());
    assert!(state.focused_machine.is_none());
}
