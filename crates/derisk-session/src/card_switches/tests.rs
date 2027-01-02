use super::*;

#[test]
fn what_was_switched_off_is_given_back_once() {
    let folder = env::temp_dir().join(format!("derisk-card-switches-{}", std::process::id()));
    let switches = CardSwitches {
        settings: folder.join("settings.conf"),
        overrides: folder.join("overrides"),
    };
    fs::create_dir_all(&switches.overrides).unwrap();
    let maps = switches.overrides.join("org.example.Maps");
    let off = "[Context]\nshared=!network;\ndevices=!dri;kvm;\n";
    fs::write(&maps, off).unwrap();
    let only = switches.overrides.join("org.example.Only");
    fs::write(&only, "[Context]\ndevices=!dri;\n").unwrap();
    let settings = "power.low_power = on\ngraphics.off = steam\nmachines.show = true\n";
    fs::write(&switches.settings, settings).unwrap();

    switches.forget().unwrap();
    let read = |file: &Path| fs::read_to_string(file).unwrap();
    assert_eq!(read(&maps), "[Context]\nshared=!network;\ndevices=kvm;\n");
    assert_eq!(read(&only), "[Context]\n");
    assert_eq!(
        read(&switches.settings),
        "power.low_power = on\nmachines.show = true\n"
    );

    // One set by hand since then is theirs.
    fs::write(&maps, off).unwrap();
    switches.forget().unwrap();
    assert_eq!(read(&maps), off);
    fs::remove_dir_all(folder).unwrap();
}
