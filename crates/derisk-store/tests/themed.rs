//! Says which of the real catalogues' apps get a picture of the icon theme,
//! when `FLATHUB_APPSTREAM` and `SHELVES` (the folder with the other lists)
//! name them. `cargo test -p derisk-store --test themed -- --ignored --nocapture`.

use std::{fs::File, path::Path};

use derisk_store::{Catalog, Known, Platform, Shelves, Themed, appstream};

#[test]
#[ignore = "needs FLATHUB_APPSTREAM and SHELVES"]
fn chooses_for_every_app() {
    let language = appstream::Language::new("en_GB.UTF-8");
    let read = |path: &Path| appstream::parse(File::open(path).unwrap(), &language).unwrap();
    let flathub = std::env::var("FLATHUB_APPSTREAM").expect("FLATHUB_APPSTREAM");
    let catalog = Catalog::new(read(Path::new(&flathub)));
    let shelves = std::env::var("SHELVES").expect("SHELVES");
    let lists = ["winget", "homebrew", "fdroid", "izzy"];
    let path = |list| Path::new(&shelves).join(list).join("appstream.xml.gz");
    let shelves = Shelves::new(lists.into_iter().flat_map(|list| read(&path(list))));
    let themed = Themed::new(derisk_icons::app_icons());
    let started = std::time::Instant::now();
    let known = Known::new(Some(&catalog), Some(&shelves));
    println!("known in {:?}", started.elapsed());
    let say = |app: &derisk_store::App| {
        let picture = themed.picture(app, &known);
        if let Some(picture) = &picture {
            println!("{}\t{}\t{picture}", app.id(), app.component.name);
        }
        let icon = known.icon(app).filter(|_| app.picture().is_none());
        if picture.is_none() && icon.is_some() {
            println!("{}\t{}\tflathub's icon", app.id(), app.component.name);
        }
        usize::from(picture.is_some())
    };
    let started = std::time::Instant::now();
    let flathub: usize = catalog.apps().iter().map(say).sum();
    println!("flathub: {flathub} of {}", catalog.apps().len());
    for platform in [Platform::Android, Platform::Windows, Platform::MacOs] {
        let all = shelves.of(platform, None);
        let of: usize = all.map(|entry| say(entry.first())).sum();
        println!(
            "{platform:?}: {of} of {}",
            shelves.of(platform, None).count()
        );
    }
    println!("chosen in {:?}", started.elapsed());
}
