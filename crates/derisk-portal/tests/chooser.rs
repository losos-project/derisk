//! What apps ask of the file chooser, as Files' picker is asked it.

use std::{collections::HashMap, fs, path::Path};

use ashpd::{
    desktop::file_chooser::{
        Choice, FileFilter, OpenFileOptions, SaveFileOptions, SaveFilesOptions,
    },
    zbus::{
        OwnedVariant, Type, Variant,
        wire::{LE, serialized::Context, to_bytes},
    },
};
use derisk_file_choice::{Answer, Rule, What};
use derisk_portal::chooser::Chooser;

/// Options as they come over the bus, which is the only way to name a path.
fn sent<T>(options: &[(&str, Variant<'_>)]) -> T
where
    T: serde::de::DeserializeOwned + Type,
{
    let options: HashMap<&str, OwnedVariant> = options
        .iter()
        .map(|(key, value)| (*key, value.try_to_owned().unwrap()))
        .collect();
    let context = Context::new(LE, 0);
    to_bytes(context, &options)
        .unwrap()
        .deserialize()
        .unwrap()
        .0
}

fn bytes(path: &Path) -> Vec<u8> {
    let mut bytes = path.as_os_str().as_encoded_bytes().to_vec();
    bytes.push(0);
    bytes
}

#[test]
fn opening_says_what_to_open_and_which_files_fit() {
    let pictures = FileFilter::new("Pictures").mimetype("image/*");
    let text = FileFilter::new("Text").glob("*.txt").mimetype("text/plain");
    let options = OpenFileOptions::default()
        .set_accept_label("_Im__port")
        .set_multiple(true)
        .set_filters([pictures.clone(), text.clone()])
        .set_current_filter(text.clone())
        .set_choices([
            Choice::new("encoding", "Encoding", "")
                .insert("utf8", "Unicode")
                .insert("latin1", "Western"),
            Choice::boolean("links", "Follow links", true),
            Choice::new("empty", "Empty", ""),
        ]);
    let chooser = Chooser::open("Import", &options);
    let request = chooser.request();
    assert_eq!(request.accept, "Im_port");
    assert_eq!((request.what, request.filter), (What::Files, 1));
    let rules = [Rule::Name("*.txt".into()), Rule::Type("text/plain".into())];
    assert_eq!(request.filters[1].rules, rules);
    let chosen: Vec<_> = request.choices.iter().map(|c| c.chosen.as_str()).collect();
    assert_eq!(chosen, ["utf8", "true", "false"]);

    let picked = chooser
        .picked(&Answer {
            uris: vec!["file:///tmp/a%20b".into()],
            choices: vec![("links".into(), "false".into())],
            filter: 0,
            writable: false,
        })
        .unwrap();
    assert_eq!(picked.uris()[0].as_str(), "file:///tmp/a%20b");
    assert_eq!(picked.choices(), [("links".into(), "false".into())]);
    let foreign = Answer {
        uris: vec!["https://example.org".into()],
        ..Answer::default()
    };
    assert!(chooser.picked(&foreign).is_err());

    let folder = OpenFileOptions::default()
        .set_directory(true)
        .set_current_filter(pictures);
    let chooser = Chooser::open("", &folder);
    assert_eq!(chooser.request().what, What::Folder);
    assert_eq!(chooser.request().filters.len(), 1);
}

#[test]
fn saving_starts_at_the_file_that_was_open() {
    let named = SaveFileOptions::default().set_current_name("new.txt");
    assert_eq!(Chooser::save("", &named).request().name, "new.txt");
    let file = bytes(Path::new("/home/me/My notes/old.txt"));
    let options: SaveFileOptions = sent(&[("current_file", file.into())]);
    let chooser = Chooser::save("Save", &options);
    let request = chooser.request();
    assert_eq!(
        (request.what, request.name.as_str()),
        (What::Save, "old.txt")
    );
    let folder = request.folder.as_deref();
    assert_eq!(folder, Some("file:///home/me/My%20notes"));
}

#[test]
fn several_files_are_saved_under_names_that_are_free() {
    let name = format!("derisk-chooser-{}", std::process::id());
    let dir = std::env::temp_dir().join(name);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("a.png"), "").unwrap();
    let names = ["a.png", "b", "b", "/etc/c"].map(|name| bytes(Path::new(name)));
    let options: SaveFilesOptions = sent(&[("files", names.to_vec().into())]);
    let chooser = Chooser::save_several("", &options);
    let request = chooser.request();
    assert_eq!(
        (request.what, request.accept.as_str()),
        (What::Folder, "Save")
    );
    let uri = format!("file://{}", dir.display());
    let answer = Answer {
        uris: vec![uri.clone()],
        ..Answer::default()
    };
    let picked = chooser.picked(&answer);
    fs::remove_dir_all(&dir).unwrap();
    let picked = picked.unwrap();
    let saved: Vec<_> = picked.uris().iter().map(ashpd::Uri::as_str).collect();
    let names = ["a%20%281%29.png", "b", "b%20%281%29", "c"];
    assert_eq!(saved, names.map(|name| format!("{uri}/{name}")));
}
