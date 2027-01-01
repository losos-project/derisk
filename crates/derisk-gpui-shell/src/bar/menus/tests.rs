use super::Bar;

#[test]
fn a_notch_has_half_of_the_menus_on_each_side() {
    assert_eq!(Bar::halves(6, 185.0), [0..3, 3..6]);
    // The title is on the left, so the odd one is on the right.
    assert_eq!(Bar::halves(5, 185.0), [0..2, 2..5]);
    assert_eq!(Bar::halves(5, 0.0), [0..5, 5..5]);
    assert_eq!(Bar::halves(0, 185.0), [0..0, 0..0]);
}
