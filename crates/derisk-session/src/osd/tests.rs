use super::*;

#[test]
fn it_stays_its_time_after_the_last_key() {
    let mut layer = Layer::default();
    assert!(!layer.expire(Instant::now()));
    let told = |text: &str| Told::new("input-keyboard", text);
    layer.tell(Some(told("Slovak")));
    layer.tell(Some(told("English (US)")));
    let told_last = layer.told.as_mut().expect("it was just told");
    assert_eq!(told_last.0, told("English (US)"));
    // Nothing drew it yet, so its time has not begun.
    let since = Instant::now();
    assert!(told_last.1.is_none());
    told_last.1 = Some(since);
    assert!(!layer.expire(since + OsdView::stays() / 2));
    assert!(layer.expire(since + OsdView::stays()));
    assert_eq!(layer.told, None);
}
