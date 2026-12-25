//! What failed once and is told, or asked for again.

use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

use derisk_store::{Page, Said, StoreModel, reviews::Reviews};

use super::fake::Fake;

const CHESS: &str = "org.example.Chess";

#[test]
fn an_app_that_does_not_open_is_told_by_name() {
    let (fake, mut store) = Arc::new(Fake::default()).loaded();
    fake.answer(
        "run",
        Err("runtime/org.gnome.Platform/x86_64/50 not installed"),
    );
    store.open(CHESS);
    Fake::until(&mut store, "the failure", |store| {
        matches!(&store.status, Some(Err(_)))
    });
    assert_eq!(
        store.status,
        Some(Err(
            "Chess did not open: runtime/org.gnome.Platform/x86_64/50 not installed".into()
        ))
    );
}

/// How often [`offline`] was asked.
static ASKED: AtomicUsize = AtomicUsize::new(0);

fn offline(_: &str, _: &str) -> Result<Reviews, String> {
    ASKED.fetch_add(1, Ordering::Relaxed);
    Err("no network".into())
}

#[test]
fn reviews_that_failed_are_asked_for_again() {
    let mut store = StoreModel::on(Arc::new(Fake::default()), offline);
    Fake::settle(&mut store);
    // What drawing the page does, many times over.
    let draw = |store: &mut StoreModel, times: usize| {
        store.ask_reviews(CHESS);
        Fake::until(store, "the failure", |store| {
            matches!(store.said.get(CHESS), Some(Said::Failed(_)))
        });
        store.ask_reviews(CHESS);
        assert_eq!(ASKED.load(Ordering::Relaxed), times);
    };
    store.go(Page::App(CHESS.into()));
    draw(&mut store, 1);
    store.back();
    store.go(Page::App(CHESS.into()));
    draw(&mut store, 2);
    store.refresh();
    Fake::settle(&mut store);
    draw(&mut store, 3);
}
