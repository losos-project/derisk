use super::*;

#[test]
fn only_the_built_in_display_has_the_notch() {
    let dir = env::temp_dir().join(format!("derisk-notch-{}", std::process::id()));
    let connect = |name: &str, status: &str| {
        fs::create_dir_all(dir.join(name)).unwrap();
        fs::write(dir.join(name).join("status"), status).unwrap();
    };
    connect("card1-eDP-1", "connected\n");
    connect("card1-HDMI-A-1", "disconnected\n");
    assert!(Notch::is_built_in_alone(&dir));
    connect("card1-HDMI-A-1", "connected\n");
    assert!(!Notch::is_built_in_alone(&dir));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_file_holds_thousandths() {
    let file = env::temp_dir().join(format!("derisk-notch-width-{}", std::process::id()));
    let read = |text: &str| {
        fs::write(&file, text).unwrap();
        Notch::read(&file)
    };
    assert_eq!(read("115"), Some(0.115));
    assert_eq!(read("0\n"), Some(0.0));
    assert_eq!(read("900"), None);
    assert_eq!(read("wide"), None);
    fs::remove_file(&file).unwrap();
}
