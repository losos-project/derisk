//! What is on, in calendars as services and apps write them.

use derisk_calendar::{Calendar, NaiveDate, Occurrence, Zone};

fn day(text: &str) -> NaiveDate {
    text.parse().unwrap()
}

/// What is on from `first` to `last` in Bratislava, as `start, end, title`.
fn on(events: &str, first: &str, last: &str) -> Vec<String> {
    let file = format!("BEGIN:VCALENDAR\n{events}\nEND:VCALENDAR\n");
    let here = Zone::named("Europe/Bratislava").expect("the system's time zones");
    let calendar = Calendar::read(file.as_bytes()).unwrap();
    let on = calendar.between(day(first), day(last), &here);
    let line = |on: &Occurrence| {
        let (start, end) = (on.start.format("%d.%m. %H:%M"), on.end.format("%H:%M"));
        format!("{start} {end} {}", on.title)
    };
    on.iter().map(line).collect()
}

fn event(lines: &str) -> String {
    format!("BEGIN:VEVENT\nUID:1\nSUMMARY:Standup\n{lines}\nEND:VEVENT")
}

#[test]
fn times_are_on_the_clock_of_the_person() {
    let new_york = event("DTSTART;TZID=America/New_York:20270310T090000\nDURATION:PT1H");
    // The US changes its clocks two weeks before Europe does.
    assert_eq!(
        on(&new_york, "2027-03-10", "2027-03-10"),
        ["10.03. 15:00 16:00 Standup"]
    );
    let utc = event("DTSTART:20270701T220000Z\nDTEND:20270701T233000Z");
    assert_eq!(
        on(&utc, "2027-07-02", "2027-07-02"),
        ["02.07. 00:00 01:30 Standup"]
    );
    assert_eq!(on(&utc, "2027-07-01", "2027-07-01"), [""; 0]);
    let floating = event("DTSTART:20270701T080000");
    assert_eq!(
        on(&floating, "2027-07-01", "2027-07-01"),
        ["01.07. 08:00 08:00 Standup"]
    );
}

#[test]
fn a_weekly_event_keeps_its_time_when_the_clocks_change() {
    let weekly = event(
        "DTSTART;TZID=Europe/Bratislava:20270322T090000\n\
         DTEND;TZID=Europe/Bratislava:20270322T100000\n\
         RRULE:FREQ=WEEKLY;BYDAY=MO;UNTIL=20270405T070000Z",
    );
    let all = [
        "22.03. 09:00 10:00 Standup",
        "29.03. 09:00 10:00 Standup",
        "05.04. 09:00 10:00 Standup",
    ];
    assert_eq!(on(&weekly, "2027-03-01", "2027-05-31"), all);
}

#[test]
fn whole_days_end_before_their_last() {
    let trip = event("DTSTART;VALUE=DATE:20270105\nDTEND;VALUE=DATE:20270107");
    assert_eq!(
        on(&trip, "2027-01-06", "2027-01-06"),
        ["05.01. 00:00 00:00 Standup"]
    );
    assert_eq!(on(&trip, "2027-01-07", "2027-01-07"), [""; 0]);
    let birthday = event("DTSTART;VALUE=DATE:20000229\nRRULE:FREQ=YEARLY");
    assert_eq!(on(&birthday, "2028-02-29", "2028-02-29").len(), 1);
    assert_eq!(on(&birthday, "2027-02-01", "2027-03-31"), [""; 0]);
}

#[test]
fn one_time_of_a_series_is_moved_and_another_left_out() {
    let series = event(
        "DTSTART;TZID=Europe/Bratislava:20270104T090000\nDURATION:PT15M\n\
         RRULE:FREQ=DAILY;COUNT=4\nEXDATE;TZID=Europe/Bratislava:20270105T090000",
    );
    let moved = "BEGIN:VEVENT\nUID:1\nSUMMARY:Late\nRECURRENCE-ID:20270106T080000Z\n\
                 DTSTART;TZID=Europe/Bratislava:20270106T110000\nDURATION:PT15M\nEND:VEVENT";
    let gone = "BEGIN:VEVENT\nUID:1\nSTATUS:CANCELLED\n\
                RECURRENCE-ID;TZID=Europe/Bratislava:20270107T090000\n\
                DTSTART;TZID=Europe/Bratislava:20270107T090000\nEND:VEVENT";
    let all = on(
        &format!("{series}\n{moved}\n{gone}"),
        "2027-01-01",
        "2027-01-31",
    );
    assert_eq!(
        all,
        ["04.01. 09:00 09:15 Standup", "06.01. 11:00 11:15 Late"]
    );
}

/// Outlook's names are not the system's, so its own description counts.
#[test]
fn a_zone_only_the_calendar_knows_is_followed() {
    let zone = "BEGIN:VTIMEZONE\nTZID:Customized Time Zone\n\
        BEGIN:STANDARD\nDTSTART:16010101T020000\nTZOFFSETFROM:-0400\nTZOFFSETTO:-0500\n\
        RRULE:FREQ=YEARLY;INTERVAL=1;BYDAY=1SU;BYMONTH=11\nEND:STANDARD\n\
        BEGIN:DAYLIGHT\nDTSTART:16010101T020000\nTZOFFSETFROM:-0500\nTZOFFSETTO:-0400\n\
        RRULE:FREQ=YEARLY;INTERVAL=1;BYDAY=2SU;BYMONTH=3\nEND:DAYLIGHT\nEND:VTIMEZONE";
    let meeting = event(
        "DTSTART;TZID=\"Customized Time Zone\":20270310T090000\nDURATION:PT1H\n\
         RRULE:FREQ=WEEKLY;COUNT=2",
    );
    let both = ["10.03. 15:00 16:00 Standup", "17.03. 14:00 15:00 Standup"];
    assert_eq!(
        on(&format!("{zone}\n{meeting}"), "2027-03-01", "2027-03-31"),
        both
    );
}

#[test]
fn whole_days_come_first_and_alarms_are_not_the_event() {
    let early =
        event("DTSTART:20270105T050000Z\nBEGIN:VALARM\nDURATION:PT9H\nSUMMARY:Alarm\nEND:VALARM");
    let whole = event("DTSTART;VALUE=DATE:20270105").replace("UID:1", "UID:2");
    let all = on(&format!("{early}\n{whole}"), "2027-01-05", "2027-01-05");
    assert_eq!(
        all,
        ["05.01. 00:00 00:00 Standup", "05.01. 06:00 06:00 Standup"]
    );
}

/// A calendar from a link is anybody's.
#[test]
fn a_hostile_calendar_neither_stops_nor_stalls_it() {
    let every_second = event("DTSTART:19700101T000000Z\nRRULE:FREQ=SECONDLY");
    let many = vec![every_second; 200].join("\n");
    let started = std::time::Instant::now();
    assert_eq!(on(&many, "2027-01-01", "2027-01-31"), [""; 0]);
    assert!(started.elapsed().as_secs() < 20, "{:?}", started.elapsed());
    for odd in [
        "DTSTART:99999999T999999Z",
        "DTSTART;VALUE=DATE:99991231\nDURATION:P999999W\nRRULE:FREQ=YEARLY;INTERVAL=65535",
        "DTSTART:00010101T000000Z\nRRULE:FREQ=MONTHLY;BYMONTHDAY=31;BYMONTH=2",
        "DTSTART:20270101T000000Z\nRRULE:FREQ=;UNTIL=;COUNT=-1\nEXDATE:,,,",
        "DTSTART;TZID=../../etc/passwd:20270101T000000\nDTEND:19000101T000000",
    ] {
        on(&event(odd), "2027-01-01", "2027-01-31");
    }
    assert!(Calendar::read(b"<html>Sign in</html>").is_none());
    assert!(Calendar::read(b"BEGIN:VCALENDAR\nBEGIN:VEVENT\nDTSTART:2027").is_some());
}
