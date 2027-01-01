use super::*;

#[test]
fn every_object_is_where_the_file_says() {
    let pdf = TestPage::pdf();
    let (_, table) = pdf.rsplit_once("startxref\n").unwrap();
    let table: usize = table.lines().next().unwrap().parse().unwrap();
    let mut entries = pdf[table..].lines().skip(3);
    for number in 1..=4 {
        let start: usize = entries.next().unwrap()[..10].parse().unwrap();
        assert!(pdf[start..].starts_with(&format!("{number} 0 obj\n")));
    }
    assert_eq!(entries.next(), Some("trailer"));
}

#[test]
fn what_is_drawn_is_as_long_as_it_says() {
    let pdf = TestPage::pdf();
    let (_, drawn) = pdf.split_once("stream\n").unwrap();
    let (drawn, _) = drawn.split_once("endstream").unwrap();
    assert!(pdf.contains(&format!("<</Length {}>>", drawn.len())));
}
