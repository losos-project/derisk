//! Finding icons in the themes on disk.

use std::fs;

use derisk_shell_ui::icons;

#[test]
fn icons_come_from_the_set_theme_then_hicolor_then_other_themes_then_pixmaps() {
    let root = std::env::temp_dir().join(format!("derisk-icons-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let icons_dir = root.join("icons");
    let pixmaps = root.join("pixmaps");
    let png = |path: std::path::PathBuf, size: u32| {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        image::RgbaImage::from_pixel(size, size, image::Rgba([255, 0, 0, 255]))
            .save(&path)
            .unwrap();
        path
    };
    let small = png(icons_dir.join("hicolor/32x32/apps/foot.png"), 32);
    let big = png(icons_dir.join("hicolor/128x128/apps/foot.png"), 128);
    let svg = icons_dir.join("hicolor/scalable/apps/foot.svg");
    fs::create_dir_all(svg.parent().unwrap()).unwrap();
    fs::write(
        &svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16"><rect width="16" height="16" fill="#00f"/></svg>"##,
    )
    .unwrap();
    let generic = png(
        icons_dir.join("Adwaita/48x48/places/system-file-manager.png"),
        48,
    );
    let pixmap = png(pixmaps.join("legacy.png"), 48);
    let themed = icons_dir.join("Themed/scalable/apps/foot.svg");
    fs::create_dir_all(themed.parent().unwrap()).unwrap();
    fs::copy(&svg, &themed).unwrap();
    // Of drawings for several sizes, the one for the nearest.
    let drawn = [16, 32, 64].map(|side| {
        let path = icons_dir.join(format!("hicolor/{side}x{side}/mimetypes/text-plain.svg"));
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::copy(&svg, &path).unwrap();
        path
    });
    let roots = (vec![icons_dir.clone()], vec![pixmaps.clone()]);
    let unset = icons::theme_chain("", &roots.0);
    let find = |name, want| icons::find_in(name, want, &roots.0, &roots.1, &unset);

    // The smallest PNG at least as big, else the SVG, else a smaller PNG.
    assert_eq!(find("foot", 64), Some(big.clone()));
    assert_eq!(find("foot", 32), Some(small));
    assert_eq!(find("foot", 256), Some(svg.clone()));
    assert_eq!(find("system-file-manager", 64), Some(generic));
    assert_eq!(find("text-plain", 32), Some(drawn[1].clone()));
    assert_eq!(find("legacy", 64), Some(pixmap));
    assert_eq!(find(big.to_str().unwrap(), 64), Some(big.clone()));
    assert_eq!(find("../foot", 64), None);
    assert_eq!(find("missing", 64), None);
    // A set theme comes before hicolor, as the spec has it.
    let set = icons::theme_chain("Themed", &roots.0);
    assert_eq!(
        icons::find_in("foot", 64, &roots.0, &roots.1, &set),
        Some(themed)
    );

    // Decoded no bigger than asked, in both formats.
    assert_eq!(icons::load(&big, 64).unwrap().dimensions(), (64, 64));
    let blue = icons::load(&svg, 64).unwrap();
    assert_eq!(blue.dimensions(), (64, 64));
    assert_eq!(blue.get_pixel(0, 0).0, [0, 0, 255, 255]);
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn action_icons_come_from_papirus() {
    let root = std::env::temp_dir().join(format!("derisk-papirus-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let write = |rel: &str| {
        let path = root.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(
            &path,
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16"><rect width="16" height="16" fill="#f44336"/></svg>"##,
        )
        .unwrap();
        path
    };
    // Papirus's own layout: symbolic icons beside the sized directories.
    let symbolic = write("Papirus-Dark/symbolic/actions/window-close-symbolic.svg");
    write("Papirus-Dark/16x16/actions/window-close.svg");
    let plain = write("Papirus/16x16/places/folder.svg");
    // And Papirus's layout since 2025, a level deeper under each size,
    // where the colored category icon beside it would mask to a blob.
    let science = write("Papirus/16x16/symbolic/categories/applications-science-symbolic.svg");
    write("Papirus/16x16/categories/applications-science.svg");
    // A big plain icon is a picture, never used as a mask.
    write("Papirus/48x48/actions/list-add.svg");
    // And an app's icon, or a category's, is one at any size, in Papirus's
    // layout and Breeze's.
    write("Papirus/16x16/apps/applications-all.svg");
    write("Papirus/16x16/categories/applications-all.svg");
    write("Papirus/apps/16/applications-all.svg");
    let roots = [root.clone()];
    let papirus = icons::theme_chain("", &roots);
    let find = |name| icons::find_action_in(name, &roots, &papirus);

    // Without a set theme: the symbolic variant first, Papirus-Dark before
    // Papirus, any context.
    assert_eq!(find("window-close"), Some(symbolic.clone()));
    assert_eq!(find("folder"), Some(plain));
    assert_eq!(find("applications-science"), Some(science));
    assert_eq!(find("../folder"), None);
    assert_eq!(find("list-add"), None);
    assert_eq!(find("applications-all"), None);

    // A theme outside the chain gives its symbolic icons, never a picture.
    write("Humanity/devices/16/printer.svg");
    assert_eq!(find("printer"), None);
    let printer = write("Adwaita/symbolic/devices/printer-symbolic.svg");
    assert_eq!(find("printer"), Some(printer));

    // A set theme and the themes it inherits come first, Adwaita-style
    // `scalable/actions` included; Papirus fills in what they lack.
    let breeze = write("Breeze/actions/16/window-close.svg");
    let adwaita = write("Adwaita/scalable/actions/go-up-symbolic.svg");
    fs::write(
        root.join("Breeze/index.theme"),
        "[Icon Theme]\nName=Breeze\nInherits=Adwaita,hicolor\n",
    )
    .unwrap();
    let chain = icons::theme_chain("Breeze", &roots);
    assert_eq!(
        chain,
        [
            "Breeze",
            "Adwaita",
            "hicolor",
            "Papirus-Dark",
            "Papirus",
            "Papirus-Light"
        ]
    );
    let find = |name| icons::find_action_in(name, &roots, &chain);
    assert_eq!(find("window-close"), Some(breeze));
    assert_eq!(find("go-up"), Some(adwaita));
    assert_eq!(
        find("folder"),
        Some(root.join("Papirus/16x16/places/folder.svg"))
    );
    // Themes that inherit each other, or name a path, end the chain.
    fs::write(
        root.join("Adwaita/index.theme"),
        "[Icon Theme]\nInherits=Breeze,../etc\n",
    )
    .unwrap();
    assert_eq!(icons::theme_chain("Breeze", &roots).len(), 6);

    // Without the theme each icon still has a glyph.
    assert_eq!(icons::glyph("system-lock-screen"), "🔒");
    assert_eq!(icons::glyph("battery-level-80-charging"), "⚡");
    assert_eq!(icons::glyph("no-such-icon"), "•");
    assert_eq!(icons::battery(84, false), "battery-level-80");
    assert_eq!(icons::battery(100, true), "battery-level-100-charging");
    assert_eq!(icons::battery(3, false), "battery-level-0");
    fs::remove_dir_all(&root).unwrap();
}
