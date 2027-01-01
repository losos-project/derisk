use super::*;

/// What `lpoptions -p Office -l` prints for a driverless laser printer.
fn laser() -> &'static str {
    "PageSize/Media Size: A4 Env10 EnvDL *Letter A4.Borderless Custom.WIDTHxHEIGHT\n\
                     InputSlot/Media Source: Auto *Main Manual\n\
                     ColorModel/Output Mode: FastGray *Gray\n\
                     Duplex/Duplex: None *DuplexNoTumble DuplexTumble\n\
                     OutputBin/OutputBin: *FaceDown\n\
                     StapleLocation/Staple Location: *None UpperLeft\n\
                     cupsFinishingTemplate/cupsFinishingTemplate: *none\n"
}

fn labels(setting: &Setting) -> Vec<&str> {
    setting.choices.iter().map(|c| &*c.label).collect()
}

#[test]
fn a_setting_is_offered_in_words_when_there_is_a_choice() {
    let settings = Setting::read(laser());
    let names: Vec<&str> = settings.iter().map(|s| &*s.label).collect();
    assert_eq!(
        names,
        [
            "Paper size",
            "Paper tray",
            "Colour",
            "Two-sided",
            "Staple Location"
        ]
    );
    assert_eq!(
        labels(&settings[0]),
        [
            "A4",
            "Envelope 10",
            "Envelope DL",
            "Letter",
            "A4, borderless"
        ]
    );
    assert_eq!(settings[0].chosen, Some(3));
    assert_eq!(labels(&settings[3]), ["Off", "Long edge", "Short edge"]);
    assert_eq!(settings[3].choices[1].value, "DuplexNoTumble");
    assert_eq!(labels(&settings[4]), ["Off", "Upper left"]);
}

#[test]
fn names_are_split_into_words_and_sizes_are_not() {
    let words = |name| Choice::words(name);
    assert_eq!(words("PhotographicGlossy"), "Photographic glossy");
    assert_eq!(words("Tray2"), "Tray 2");
    assert_eq!(words("100x150mm"), "100x150mm");
    assert_eq!(words("A4"), "A4");
}
