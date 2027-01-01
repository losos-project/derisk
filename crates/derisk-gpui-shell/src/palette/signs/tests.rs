//! Where the signs are named.

use super::Sign;

#[test]
fn a_sign_is_named_once() {
    assert_eq!(Sign::of("Files"), Some('/'));
    assert_eq!(Sign::of("Apps"), None);
    let keys = Sign::after("Esc close", &["Apps", "Files", "Commands"]);
    assert_eq!(keys, "Esc close   @ Windows   ? Assistant");
}
