//! What is written on each sheet.

use derisk_nearest::Nearest;
use derisk_words::t;

use crate::{
    Brand, Colour,
    apart::{
        sheet::{Mark, Sheet},
        tile::Tile,
    },
    desktop::Desktop,
};

impl Sheet {
    fn row(svg: &mut String, tiles: [(&str, &str, [f32; 3]); 4]) {
        for (i, (title, text, [r, g, b])) in tiles.into_iter().enumerate() {
            let i: f32 = i.nearest();
            Tile {
                at: [28.0 + 238.0 * i, 30.0, 230.0, 565.0],
                title,
                text,
                edge: Some(Colour { r, g, b }),
                fill: Brand::Line.colour(),
                ink: Brand::Ink.colour(),
                size: 42.0,
            }
            .draw(svg);
        }
    }

    fn hardware(svg: &mut String, mark: Mark) {
        let parts = [
            (t!("Wi-Fi card"), [40.0, 40.0, 440.0, 160.0], Mark::Network),
            (t!("USB ports"), [520.0, 40.0, 440.0, 160.0], Mark::None),
            (t!("Graphics"), [40.0, 232.0, 280.0, 160.0], Mark::None),
            (
                t!("Processor and memory"),
                [352.0, 232.0, 608.0, 160.0],
                Mark::None,
            ),
            (t!("Disk"), [40.0, 424.0, 920.0, 160.0], Mark::Disk),
        ];
        for (title, at, part) in parts {
            let (fill, ink) = match (part, mark) {
                (Mark::Network, Mark::Network) | (Mark::Disk, Mark::Disk) => {
                    (Brand::Accent.colour(), Brand::Ground)
                }
                (Mark::Disk, Mark::Erase) => (Brand::Rose.colour(), Brand::Ink),
                _ => (Brand::Sunk.to(Brand::Line, 0.7), Brand::Ink),
            };
            let text = match (part, mark) {
                (Mark::Disk, Mark::Erase) => t!("Everything on it goes"),
                _ => "",
            };
            Tile {
                at,
                title,
                text,
                edge: None,
                fill,
                ink: ink.colour(),
                size: 48.0,
            }
            .draw(svg);
        }
    }

    fn plain(svg: &mut String, title: &str, text: &str) {
        let (w, h) = Self::SIZE;
        Tile {
            at: [0.0, 0.0, w, h],
            title,
            text,
            edge: Some(Brand::Accent.colour()),
            fill: Brand::Line.colour(),
            ink: Brand::Ink.colour(),
            size: 64.0,
        }
        .draw(svg);
    }

    pub(super) fn face(self) -> String {
        let (w, h) = Self::SIZE;
        let mut svg = format!(
            r#"<rect width="{w}" height="{h}" fill="{}"/>"#,
            Brand::Ground
        );
        match self {
            Self::Hardware(mark) => Self::hardware(&mut svg, mark),
            Self::Host => Self::plain(
                &mut svg,
                t!("The host"),
                t!(
                    "Linux with KVM and the desktop.\nIt is read-only, and every block of it\nis checked as it is read."
                ),
            ),
            Self::Guards => Self::row(
                &mut svg,
                [
                    (
                        t!("Network"),
                        t!("Holds the\nnetwork cards"),
                        [232.0, 150.0, 62.0],
                    ),
                    ("USB", t!("Holds the\nUSB ports"), [226.0, 200.0, 76.0]),
                    (
                        t!("Files"),
                        t!("Mounts drives,\nhas no network"),
                        [98.0, 180.0, 116.0],
                    ),
                    (
                        t!("Tor"),
                        t!("The way out in\nschizo mode"),
                        [150.0, 118.0, 206.0],
                    ),
                ],
            ),
            Self::Apps => Self::row(
                &mut svg,
                [
                    (
                        t!("Flathub"),
                        t!("One machine\nfor all its apps"),
                        [76.0, 134.0, 214.0],
                    ),
                    (
                        t!("The Agent"),
                        t!("Works on\na copy"),
                        [148.0, 162.0, 176.0],
                    ),
                    (
                        t!("Untrusted"),
                        t!("One you made\nand labelled"),
                        [208.0, 72.0, 76.0],
                    ),
                    (
                        t!("Windows"),
                        t!("Its apps open\nbeside yours"),
                        [232.0, 150.0, 62.0],
                    ),
                ],
            ),
            Self::Home => Self::plain(
                &mut svg,
                t!("Your home"),
                t!(
                    "An encrypted volume of its own.\nYour password opens it,\nand nobody else’s does."
                ),
            ),
            Self::Desktop => svg += &Desktop::body(w, h),
        }
        svg
    }
}
