use super::*;
use derisk_geom::geom::rect;

fn typed(keyboard: &mut Keyboard, text: &str) -> Vec<Output> {
    text.chars()
        .flat_map(|c| {
            let key = match c {
                ' ' => Key::Space,
                '\n' => Key::Enter,
                c => Key::Char(c.to_ascii_lowercase()),
            };
            keyboard.press(key)
        })
        .collect()
}

#[test]
fn starts_capitalized_and_shift_applies_once() {
    let mut k = Keyboard::new();
    let out = typed(&mut k, "hi");
    assert_eq!(
        out,
        vec![Output::Text("H".into()), Output::Text("i".into())]
    );
    k.press(Key::Shift);
    k.press(Key::Shift);
    assert_eq!(k.shift(), Shift::Lock);
    typed(&mut k, "ok");
    assert_eq!(k.word(), "HiOK");
}

#[test]
fn a_full_stop_capitalizes_the_next_word() {
    let mut k = Keyboard::new();
    typed(&mut k, "done. ");
    assert_eq!(k.shift(), Shift::Once);
}

#[test]
fn completes_from_the_word_list() {
    let mut k = Keyboard::new();
    k.reset();
    k.shift = Shift::Off;
    typed(&mut k, "tom");
    assert!(
        k.suggestions().contains(&"tomorrow".to_owned()),
        "{:?}",
        k.suggestions()
    );
}

#[test]
fn suggests_corrections_for_one_typo() {
    let p = Predictor::with_builtin_words();
    assert!(p.complete("teh", None, 3).contains(&"the".to_owned()));
    assert!(p.complete("helo", None, 3).contains(&"hello".to_owned()));
}

#[test]
fn keeps_the_case_of_the_first_letter() {
    let p = Predictor::with_builtin_words();
    assert!(p.complete("Tom", None, 3).contains(&"Tomorrow".to_owned()));
}

#[test]
fn learned_words_and_pairs_win() {
    let mut k = Keyboard::new();
    k.shift = Shift::Off;
    for _ in 0..3 {
        typed(&mut k, "derisk rocks ");
    }
    typed(&mut k, "der");
    assert_eq!(k.suggestions()[0], "derisk");
    // After "derisk " with nothing typed, the usual next word.
    k.choose("derisk");
    assert_eq!(k.suggestions()[0], "rocks");
}

#[test]
fn choosing_replaces_the_word_in_progress() {
    let mut k = Keyboard::new();
    k.shift = Shift::Off;
    typed(&mut k, "tom");
    let out = k.choose("tomorrow");
    assert_eq!(
        out,
        vec![
            Output::Backspace,
            Output::Backspace,
            Output::Backspace,
            Output::Text("tomorrow ".into())
        ]
    );
    assert_eq!(k.word(), "");
}

#[test]
fn passwords_are_not_learned() {
    let mut k = Keyboard::new();
    k.set_learning(false);
    typed(&mut k, "hunter2 ");
    assert!(!k.predictor.is_dirty());
    assert!(
        k.predictor
            .complete("hunt", None, 3)
            .iter()
            .all(|w| w != "hunter2")
    );
}

#[test]
fn learned_words_survive_a_save_and_load() {
    let dir = std::env::temp_dir().join(format!("derisk-kbd-{}", std::process::id()));
    let path = dir.join("keyboard-words");
    let mut p = Predictor::with_builtin_words();
    p.learn("smithay", Some("built"));
    p.save(&path).unwrap();
    let mut q = Predictor::with_builtin_words();
    q.load(&path);
    assert_eq!(q.complete("smi", None, 1), vec!["smithay".to_owned()]);
    assert_eq!(q.complete("", Some("built"), 1), vec!["smithay".to_owned()]);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn keys_fill_each_row_and_reach_both_edges() {
    let k = Keyboard::new();
    let area = rect(0, 500, 392, HEIGHT);
    let keys: Vec<_> = k.keys(area).collect();
    let top_row: Vec<_> = keys
        .iter()
        .filter(|(_, g)| g.loc.y == 500 + SUGGESTION_HEIGHT)
        .collect();
    assert_eq!(top_row.len(), 10);
    assert_eq!(top_row[0].1.loc.x, 0);
    let last = top_row[9].1;
    assert_eq!(last.loc.x + last.size.w, 392);
    let space = keys.iter().find(|(k, _)| *k == Key::Space).unwrap().1;
    assert!(space.size.w > 150);
    assert!(keys.iter().all(|(_, g)| g.size.h == ROW_HEIGHT));
}
