//! The desktop background, and the pictures offered for it.

use derisk_settings_model::Settings;

use super::temp_dir;

#[test]
fn wallpaper_paths_must_be_absolute() {
    let mut settings = Settings::default();
    assert!(!settings.set("wallpaper.path", "Pictures/a.png"));
    assert!(settings.set("wallpaper.path", "/a.png"));
    assert!(settings.set("wallpaper.path", ""));
    assert!(!settings.set("wallpaper.lock_screen", "lake.jpg"));
    assert!(settings.set("wallpaper.lock_screen", "/lake.jpg"));
    assert!(settings.set("wallpaper.lock_screen", ""));
    assert!(!settings.set("wallpaper.color", "red"));
    assert!(!settings.set("wallpaper.color", "#12345"));
    assert!(!settings.set("windows.corner_radius", "21"));
    let (parsed, _) = Settings::parse("wallpaper.color = #102030 # a comment\n");
    assert_eq!(
        parsed.wallpaper.color,
        derisk_settings_model::Rgb(0x10, 0x20, 0x30)
    );
}

#[test]
fn slideshow_candidates_are_folders_of_pictures() {
    use derisk_settings_model::{WallpaperKind, candidates};
    let dir = temp_dir("candidates");
    std::fs::create_dir_all(dir.join("shots")).unwrap();
    std::fs::write(dir.join("shots/a.PNG"), b"").unwrap();
    std::fs::create_dir_all(dir.join("empty")).unwrap();
    std::fs::write(dir.join("b.jpg"), b"").unwrap();
    std::fs::write(dir.join("c.webm"), b"").unwrap();
    std::fs::write(dir.join("notes.txt"), b"").unwrap();
    let dirs = [dir.clone()];
    assert_eq!(candidates(WallpaperKind::Image, &dirs), [dir.join("b.jpg")]);
    assert_eq!(
        candidates(WallpaperKind::Video, &dirs),
        [dir.join("c.webm")]
    );
    // The folder itself holds a picture (b.jpg), and so does shots/.
    assert_eq!(
        candidates(WallpaperKind::Slideshow, &dirs),
        [dir.clone(), dir.join("shots")]
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_web_background_is_an_http_address_or_a_local_file() {
    use derisk_settings_model::{WallpaperKind, web_background_url};
    assert!(web_background_url("https://example.org/#top"));
    assert!(web_background_url("http://localhost:8080/"));
    assert!(web_background_url("file:///home/me/page/index.html"));
    assert!(!web_background_url("https://"));
    assert!(!web_background_url("javascript:alert(1)"));
    assert!(!web_background_url("data:text/html,hi"));
    assert!(!web_background_url("https://example.org/a b"));

    let mut settings = Settings::default();
    settings.wallpaper.kind = WallpaperKind::Web;
    // `#` in an address is not a comment.
    settings.wallpaper.url = "https://example.org/clock.html#dark".into();
    let (parsed, warnings) = Settings::parse(&settings.to_text());
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(parsed, settings);

    let (parsed, warnings) =
        Settings::parse("wallpaper.kind = web\nwallpaper.url = javascript:alert(1)\n");
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert_eq!(parsed.wallpaper.url, "");
}

#[test]
fn pictures_and_folders_get_thumbnails() {
    let dir = temp_dir("thumbs");
    let picture = image::RgbaImage::from_pixel(1600, 900, image::Rgba([10, 20, 30, 255]));
    picture.save(dir.join("wide.png")).unwrap();
    let thumb = derisk_settings_model::thumbnail_rgba(&dir.join("wide.png")).unwrap();
    assert_eq!(thumb.source, [1600, 900]);
    assert_eq!(thumb.size, [320, 180]);
    // A folder shows its first picture.
    let thumb = derisk_settings_model::thumbnail_rgba(&dir).unwrap();
    assert_eq!(thumb.source, [1600, 900]);
    std::fs::write(dir.join("broken.png"), b"not a png").unwrap();
    assert!(derisk_settings_model::thumbnail_rgba(&dir.join("broken.png")).is_none());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_logo_goes_with_the_default_wallpaper() {
    use derisk_settings_model::{Wallpaper, WallpaperKind};
    for kind in WallpaperKind::ALL {
        let wallpaper = Wallpaper {
            kind,
            ..Wallpaper::default()
        };
        let default = kind == WallpaperKind::Default;
        assert_eq!(wallpaper.has_logo(), default, "{kind:?}");
        assert_eq!(wallpaper.has_logo_locked(), default, "{kind:?}");
    }
    let own_lock = Wallpaper {
        lock_screen: "/home/me/Pictures/lake.jpg".into(),
        ..Wallpaper::default()
    };
    assert!(own_lock.has_logo());
    assert!(!own_lock.has_logo_locked());
}
