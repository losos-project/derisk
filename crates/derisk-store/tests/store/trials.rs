//! What the store says of apps that LosOS's CI has opened.

use std::sync::Arc;

use derisk_store::Trial;

use super::fake::Fake;

/// The store with `results` as flatpak has them, and what it says of `ids`.
fn says(results: &str, ids: [&str; 3]) -> [Option<Trial>; 3] {
    let fake = Fake::default();
    let file = ("files/apps.json", results.as_bytes().to_vec());
    fake.files.lock().unwrap().push(file);
    let (_, store) = Arc::new(fake).loaded();
    let catalog = store.catalog.unwrap();
    ids.map(|id| catalog.trial(catalog.get(id).unwrap()))
}

#[test]
fn a_result_is_of_one_version() {
    let results = r#"{"platform": "linux", "apps": {
        "org.example.Paint": {"version": "2.0", "works": true},
        "org.example.Blaster": {"version": "0.3", "works": false, "why": "closes by itself"},
        "org.example.Chess": {"version": "0.9", "works": true}
    }}"#;
    let ids = [
        "org.example.Paint",
        "org.example.Blaster",
        "org.example.Chess",
    ];
    let [paint, blaster, chess] = says(results, ids).map(Option::unwrap);
    assert_eq!(
        (paint.told().as_str(), paint.mark()),
        ("Works", Some("Works"))
    );
    assert_eq!(blaster.told(), "Has problems: closes by itself");
    assert_eq!(blaster.mark(), Some("Has problems"));
    // An older version worked, which says nothing of this one.
    assert_eq!(
        (chess.told().as_str(), chess.mark()),
        ("Not tested yet", None)
    );
}

#[test]
fn without_results_it_says_nothing() {
    let ids = ["org.example.Paint"; 3];
    assert_eq!(says("not JSON", ids), [None, None, None]);
    let (_, store) = Arc::new(Fake::default()).loaded();
    let catalog = store.catalog.unwrap();
    let paint = catalog.get("org.example.Paint").unwrap();
    assert_eq!(catalog.trial(paint), None);
}
