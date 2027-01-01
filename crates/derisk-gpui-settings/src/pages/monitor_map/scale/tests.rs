use super::Map;

fn whole(map: &Map) -> Vec<[i32; 4]> {
    let round = |side: f32| derisk_nearest::Nearest::<i32>::nearest(side.round());
    map.boxes().iter().map(|sides| sides.map(round)).collect()
}

#[test]
fn monitors_stand_on_the_map_as_they_do_on_the_desk() {
    let desk = [
        ((1640, 1640), Some([0, 0, 1640, 1640])),
        ((820, 820), Some([1640, 820, 820, 820])),
    ];
    let map = Map::new(desk.into_iter(), 400.0);
    assert!((map.scale() - 10.0).abs() < 0.01);
    assert_eq!(whole(&map), [[77, 28, 164, 164], [241, 110, 82, 82]]);
}

#[test]
fn monitors_without_a_place_are_in_a_row() {
    let desk = [
        ((1200, 1200), Some([0, 0, 1200, 1200])),
        ((1200, 1200), None),
    ];
    let boxes = whole(&Map::new(desk.into_iter(), 1000.0));
    assert!(boxes[1][0] > boxes[0][0] + boxes[0][2]);
}
