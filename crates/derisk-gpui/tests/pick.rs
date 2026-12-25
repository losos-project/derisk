//! The picker's arguments, its answers and the math from a point to a pixel.

use derisk_gpui::pick::{Answer, Mode, Pick, area, to_image};

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn reads_its_arguments() {
    let pick = Pick::from_args(args(&["area", "--image", "/tmp/s.png", "--app", "Krita"]));
    assert_eq!(
        pick,
        Ok(Pick {
            mode: Mode::Area,
            image: "/tmp/s.png".into(),
            app: "Krita".into(),
        })
    );
    assert!(pick.unwrap().banner().starts_with("Krita wants a picture"));
    assert!(Pick::from_args(args(&["color"])).is_err());
    assert!(Pick::from_args(args(&["window", "--image", "x"])).is_err());
    assert!(Pick::from_args(args(&["color", "--image"])).is_err());
    assert!(
        Pick::from_args(args(&["color", "--image", "x"]))
            .unwrap()
            .banner()
            .starts_with("An app wants a color")
    );
}

#[test]
fn answers_read_back() {
    for answer in [
        Answer::Point { x: 3, y: 4 },
        Answer::Area {
            x: 1,
            y: 2,
            width: 30,
            height: 40,
        },
    ] {
        assert_eq!(answer.to_string().parse(), Ok(answer));
    }
    assert!("1 2 0 5".parse::<Answer>().is_err());
    assert!("1".parse::<Answer>().is_err());
    assert!("a b".parse::<Answer>().is_err());
}

#[test]
fn points_land_on_the_screenshots_pixels() {
    // A 2560x1600 screenshot shown in a 1280x800 window: scale 2.
    assert_eq!(to_image((0.0, 0.0), (1280.0, 800.0), (2560, 1600)), (0, 0));
    assert_eq!(
        to_image((640.5, 400.2), (1280.0, 800.0), (2560, 1600)),
        (1281, 800)
    );
    // The far edge and beyond stay on the last pixel.
    assert_eq!(
        to_image((1280.0, 900.0), (1280.0, 800.0), (2560, 1600)),
        (2559, 1599)
    );
    assert_eq!(to_image((-5.0, 10.0), (0.0, 800.0), (2560, 1600)), (0, 20));
}

#[test]
fn a_drag_makes_an_area_either_way() {
    let expected = Answer::Area {
        x: 10,
        y: 20,
        width: 91,
        height: 31,
    };
    assert_eq!(area((10, 20), (100, 50)), expected);
    assert_eq!(area((100, 50), (10, 20)), expected);
    assert_eq!(
        area((7, 7), (7, 7)),
        Answer::Area {
            x: 7,
            y: 7,
            width: 1,
            height: 1
        }
    );
}
