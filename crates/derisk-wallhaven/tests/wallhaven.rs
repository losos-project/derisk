//! What is asked, and what is taken from the answer. Nothing here goes to
//! the network.

use std::path::Path;

use derisk_wallhaven::{Answer, Kind, Order, Picture, Search};

fn value(search: &Search, name: &str) -> Option<String> {
    let found = search.query().into_iter().find(|(key, _)| *key == name);
    found.map(|(_, value)| value)
}

#[test]
fn only_safe_pictures_that_fill_the_screen_are_asked_for() {
    for order in Order::ALL {
        for words in ["", "mountain lake"] {
            let search = Search::new(words.into(), order, Some([2560, 1440]));
            assert_eq!(value(&search, "purity").unwrap(), "100");
            assert!(value(&search, "categories").unwrap().ends_with('0'));
            assert_eq!(value(&search, "atleast").unwrap(), "2560x1440");
            assert_eq!(value(&search, "ratios").unwrap(), "landscape");
        }
    }
    let phone = Search::new(String::new(), Order::Best, Some([1080, 2400]));
    assert_eq!(value(&phone, "ratios").unwrap(), "portrait");
}

#[test]
fn words_are_looked_for_and_none_shows_the_favourites() {
    let none = Search::new("  ".into(), Order::Best, None);
    assert_eq!(value(&none, "sorting").unwrap(), "toplist");
    assert_eq!(value(&none, "q"), None);
    let lake = Search::new(" lake ".into(), Order::Best, None);
    assert_eq!(value(&lake, "sorting").unwrap(), "relevance");
    assert_eq!(value(&lake, "q").unwrap(), "lake");
}

#[test]
fn the_next_page_is_of_the_same_shuffle() {
    let first = Search::new(String::new(), Order::Random, None);
    assert_eq!(value(&first, "seed"), None);
    let next = first.next(Some("wofr5w".into()));
    assert_eq!(value(&next, "page").unwrap(), "2");
    assert_eq!(value(&next, "seed").unwrap(), "wofr5w");
}

fn entry(id: &str, purity: &str, host: &str) -> String {
    format!(
        r#"{{"id":"{id}","purity":"{purity}","dimension_x":3840,"dimension_y":2160,
        "file_type":"image/png","path":"https://{host}/full/rq/wallhaven-{id}.png",
        "thumbs":{{"small":"https://th.wallhaven.cc/small/rq/{id}.jpg"}}}}"#
    )
}

#[test]
fn what_should_not_be_in_an_answer_is_left_out() {
    let data = [
        entry("rqw8z1", "sfw", "w.wallhaven.cc"),
        entry("aaaaa1", "sketchy", "w.wallhaven.cc"),
        entry("aaaaa2", "sfw", "w.wallhaven.cc.example.org"),
        entry("../../x", "sfw", "w.wallhaven.cc"),
    ]
    .join(",");
    let json =
        format!(r#"{{"data":[{data}],"meta":{{"current_page":1,"last_page":2,"seed":null}}}}"#);
    let answer = Answer::read(json.as_bytes()).unwrap();
    assert!(answer.more);
    let [picture] = &answer.pictures[..] else {
        panic!("{:?}", answer.pictures);
    };
    assert_eq!((picture.size, picture.kind), ([3840, 2160], Kind::Png));
    assert_eq!(picture.file_name(), "wallhaven-rqw8z1.png");
    assert!(Answer::read(b"<html>").is_err());
}

#[test]
fn a_kept_picture_knows_its_page() {
    let page = Picture::page(Path::new("/home/ada/Pictures/wallhaven-rqw8z1.png"));
    assert_eq!(page.unwrap(), "https://wallhaven.cc/w/rqw8z1");
    for other in ["/a/lake.png", "/a/wallhaven-.png", "/a/wallhaven-a b.png"] {
        assert_eq!(Picture::page(Path::new(other)), None);
    }
}
