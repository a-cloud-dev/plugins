use calcard::common::timezone::Tz;
use calcard::icalendar::ICalendar;

use super::expand::count_before;
use super::read::start_of;
use super::rrule;
use super::time::{When, parse_local};
use super::tree::{Node, parse};

const FIXTURES: [&str; 5] = [
    include_str!("../../tests/fixtures/nextcloud_weekly.ics"),
    include_str!("../../tests/fixtures/apple_monthly.ics"),
    include_str!("../../tests/fixtures/thunderbird_allday.ics"),
    include_str!("../../tests/fixtures/google_monthday.ics"),
    include_str!("../../tests/fixtures/floating_daily.ics"),
];

const RULES: [&str; 24] = [
    "FREQ=DAILY",
    "FREQ=DAILY;INTERVAL=3",
    "FREQ=DAILY;BYMONTH=1,3",
    "FREQ=DAILY;BYDAY=MO,TU,WE,TH,FR",
    "FREQ=WEEKLY",
    "FREQ=WEEKLY;BYDAY=TU,TH",
    "FREQ=WEEKLY;INTERVAL=2;BYDAY=SU,MO;WKST=SU",
    "FREQ=WEEKLY;INTERVAL=2;BYDAY=SU,MO;WKST=MO",
    "FREQ=MONTHLY",
    "FREQ=MONTHLY;BYMONTHDAY=31",
    "FREQ=MONTHLY;BYMONTHDAY=-1,15",
    "FREQ=MONTHLY;BYDAY=1MO",
    "FREQ=MONTHLY;BYDAY=-1FR",
    "FREQ=MONTHLY;INTERVAL=2;BYDAY=2TU,4TU",
    "FREQ=MONTHLY;BYDAY=FR;BYMONTHDAY=13",
    "FREQ=MONTHLY;BYDAY=MO,TU,WE,TH,FR;BYSETPOS=-1",
    "FREQ=YEARLY",
    "FREQ=YEARLY;BYMONTH=6,7",
    "FREQ=YEARLY;BYMONTH=11;BYDAY=4TH",
    "FREQ=YEARLY;BYYEARDAY=1,100,-1",
    "FREQ=YEARLY;BYDAY=20MO",
    "FREQ=YEARLY;INTERVAL=2;BYMONTH=1;BYDAY=SU",
    "FREQ=HOURLY;INTERVAL=5",
    "FREQ=DAILY;BYHOUR=9,15;BYMINUTE=0,30",
];

fn event(rule: &str) -> String {
    format!(
        "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nUID:x\r\nDTSTART:20260105T090000\r\nRRULE:{rule}\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n"
    )
}

fn theirs(rule: &str) -> Vec<i64> {
    let calendar = ICalendar::parse(event(rule)).ok().unwrap();
    let events = calendar.expand_dates(Tz::UTC, 10_000).events;
    events.iter().map(|one| one.start.timestamp()).collect()
}

#[test]
fn as_many_occurrences_as_another_implementation_finds() {
    let start = When::Floating(parse_local("2026-01-05T09:00:00").unwrap());
    for text in RULES {
        let theirs = theirs(text);
        for end in [
            "2026-02-01T00:00:00",
            "2027-07-15T12:00:00",
            "2031-01-05T09:00:00",
        ] {
            let end = parse_local(end).unwrap();
            let rule = rrule::parse(text, &start).unwrap();
            let ours = count_before(&rule, start.local(), end);
            assert_eq!(
                ours,
                theirs
                    .iter()
                    .filter(|at| **at < end.and_utc().timestamp())
                    .count(),
                "{text} {end}"
            );
        }
    }
}

#[test]
fn a_series_ends_with_its_count() {
    let start = When::Floating(parse_local("2026-01-05T09:00:00").unwrap());
    let rule = rrule::parse("FREQ=DAILY;COUNT=5", &start).unwrap();
    let end = parse_local("2027-01-01T00:00:00").unwrap();
    assert_eq!(count_before(&rule, start.local(), end), 5);
}

fn rules_of(node: &Node, out: &mut Vec<(String, When)>) {
    if let Ok(start) = start_of(node) {
        out.extend(
            node.all("RRULE")
                .map(|prop| (prop.value.clone(), start.clone())),
        );
    }
    for child in node.nodes() {
        rules_of(child, out);
    }
}

#[test]
fn rules_of_other_programs_stay_the_same_when_written_again() {
    let mut rules = Vec::new();
    for data in FIXTURES {
        rules_of(&parse(data).unwrap(), &mut rules);
    }
    assert!(rules.len() >= 9);
    for (text, start) in rules {
        let first = rrule::parse(&text, &start).unwrap();
        let again = rrule::parse(&rrule::format(&first, &start).unwrap(), &start).unwrap();
        assert_eq!(first, again, "{text}");
    }
}
