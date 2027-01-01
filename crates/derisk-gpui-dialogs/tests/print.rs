//! What the print dialog asks, and what it takes before it prints.

use derisk_dialogs::{Pages, Printing, Printout};
use derisk_gpui_dialogs::{Print, Said};
use derisk_gpui_kit::reading::{Screen, Sealed};
use derisk_system_settings::printers::{destination::Destination, option::Setting};
use gpui::{AppContext as _, Context, Keystroke, Window};

fn printing(printing: Printing) -> (Screen<Print>, Said<Printout>) {
    let said = Said::default();
    let answer = said.clone();
    let screen = Screen::open(468.0, |window, cx| {
        cx.new(|cx| Print::new(printing, answer, window, cx))
    });
    (screen.unwrap(), said)
}

fn found() -> Vec<Destination> {
    Destination::read("Den network none ipp://a\nBig_Office network none ipp://b\n")
}

#[test]
fn a_document_is_printed_as_the_person_says() {
    Sealed::run("a_document_is_printed_as_the_person_says", |_| {
        let letter = Printing::new("Letter", "").turned(false);
        let (mut screen, said) = printing(letter);
        // There is nowhere to print to yet.
        assert!(screen.press("Print").unwrap());
        assert_eq!(said.take(), None);
        screen
            .update(|this, _, cx| this.offer(found(), Some("Big_Office"), cx))
            .unwrap();
        // CUPS, which is not here, has nothing to say about it.
        screen.lines().unwrap();
        let listed = "PageSize/Media Size: *A4 Letter\nDuplex/Duplex: *None DuplexNoTumble\n";
        screen
            .update(|this, _, cx| this.say(Setting::read(listed), cx))
            .unwrap();
        let words = screen.words("Print").unwrap();
        // The button and the window say what they do, and so does the list.
        let twice = words.twice(&["Print"]);
        assert!(twice.is_empty(), "{twice}");
        let lines = screen.lines().unwrap();
        for line in ["Letter", "Big Office", "Paper size", "A4", "Two-sided"] {
            assert!(lines.iter().any(|shown| shown == line), "{line}: {lines:?}");
        }
        assert!(screen.press("Print").unwrap());
        let printout = said.take().unwrap();
        assert_eq!(printout.queue(), Some("Big_Office"));
        assert_eq!((printout.copies(), printout.pages()), (1, &Pages::All));
        assert_eq!(printout.option("PageSize"), Some("A4"));
        assert_eq!(printout.option("Duplex"), Some("None"));
    });
}

#[test]
fn what_makes_no_sense_is_not_printed() {
    Sealed::run("what_makes_no_sense_is_not_printed", |_| {
        let letter = Printing::new("Letter", "").as_before("Den", 2);
        let (mut screen, said) = printing(letter.clone());
        let offer = |screen: &mut Screen<Print>| {
            let offered = |this: &mut Print, _: &mut Window, cx: &mut Context<Print>| {
                this.offer(found(), Some("Big_Office"), cx);
            };
            screen.update(offered).unwrap();
        };
        offer(&mut screen);
        assert!(screen.press("Print").unwrap());
        let printout = said.take().unwrap();
        assert_eq!((printout.queue(), printout.copies()), (Some("Den"), 2));
        // One whole copy after the other, and nothing else that is unusual.
        let collated = ("collate".to_owned(), "true".to_owned());
        assert_eq!(printout.options(), [collated]);
        let (mut screen, said) = printing(letter.clone());
        offer(&mut screen);
        assert!(screen.press("Collate").unwrap() && screen.press("Reverse").unwrap());
        assert!(screen.press("Print").unwrap());
        let printout = said.take().unwrap();
        let options = ["collate", "outputorder", "number-up"].map(|name| printout.option(name));
        assert_eq!(options, [Some("false"), Some("reverse"), None]);
        let (mut screen, said) = printing(letter);
        offer(&mut screen);
        // The list of printers, and then the copies.
        for _ in 0..2 {
            screen.press_key(Keystroke::parse("tab").unwrap()).unwrap();
        }
        screen.write("x").unwrap();
        assert!(screen.press("Print").unwrap());
        assert_eq!(said.take(), None);
    });
}
