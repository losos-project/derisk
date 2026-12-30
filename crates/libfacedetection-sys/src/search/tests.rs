use super::{Results, Search};
use crate::Bgr;

#[test]
fn a_blank_picture_has_no_faces() {
    let data = vec![128; 160 * 120 * 3];
    let image = Bgr::new(&data, 160, 120, 160 * 3).unwrap();
    assert_eq!(Search::new().run(&image).count(), 0);
}

#[test]
fn the_smallest_picture_and_one_cut_short_can_be_searched() {
    let mut search = Search::new();
    let one = Bgr::new(&[9, 9, 9], 1, 1, 3).unwrap();
    assert_eq!(search.run(&one).count(), 0);
    // The last row may end where its pixels do, before its stride does.
    let data = vec![0; 100 * 32 + 33 * 3];
    let cut = Bgr::new(&data, 33, 33, 100).unwrap();
    assert_eq!(search.run(&cut).count(), 0);
}

#[test]
fn threads_can_search_at_the_same_time() {
    let data = vec![128; 64 * 64 * 3];
    let image = Bgr::new(&data, 64, 64, 64 * 3).unwrap();
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| assert_eq!(Search::new().run(&image).count(), 0));
        }
    });
}

#[test]
fn records_follow_the_count() {
    let mut results = Results::new();
    let short = |a: i16, b: i16| {
        let ([a, b], [c, d]) = (a.to_ne_bytes(), b.to_ne_bytes());
        u32::from_ne_bytes([a, b, c, d])
    };
    results.0[1] = short(97, 10);
    results.0[8] = short(-1, 0);
    results.0[9] = short(55, 20);
    let mut faces = |count: i32| {
        results.0[0] = count.cast_unsigned();
        results.records().collect::<Vec<_>>()
    };
    let two = faces(2);
    assert_eq!((two[0][0], two[0][1], two[0][14]), (97, 10, -1));
    assert_eq!((two[1][0], two[1][1]), (55, 20));
    assert_eq!(two.len(), 2);
    assert_eq!(faces(0).len(), 0);
    assert_eq!(faces(-1).len(), 0);
    // A count past the buffer's end stops at its end.
    assert_eq!(
        faces(i32::MAX).len(),
        (Results::WORDS - 1) / Results::RECORD
    );
}
