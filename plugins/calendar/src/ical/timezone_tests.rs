use super::finish::finish;
use super::time::When;
use super::timezone::{offset_at, turns};
use super::tree::parse;
use super::zones::zone;
use chrono::NaiveDate;
use chrono_tz::Tz;

fn finished(zone: &str, day: &str) -> String {
    let data = format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:x\r\nDTSTART;TZID={zone}:{day}T090000\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n"
    );
    finish(parse(&data).unwrap())
}

#[test]
fn a_zone_with_summer_time_is_described_with_its_rules() {
    let text = finished("Europe/Berlin", "20260601");
    for line in [
        "TZID:Europe/Berlin",
        "DTSTART:20250330T020000",
        "RRULE:FREQ=YEARLY;BYMONTH=3;BYDAY=-1SU",
        "DTSTART:20251026T030000",
        "RRULE:FREQ=YEARLY;BYMONTH=10;BYDAY=-1SU",
        "TZNAME:CEST",
    ] {
        assert!(text.contains(line), "{line}\n{text}");
    }
    assert_eq!(text.matches("TZOFFSETTO:+0200").count(), 1);
    assert_eq!(finish(parse(&text).unwrap()), text);
}

#[test]
fn other_rules_and_steady_zones_are_described() {
    let new_york = finished("America/New_York", "20260601");
    assert!(new_york.contains("BYMONTH=3;BYDAY=2SU"), "{new_york}");
    assert!(new_york.contains("BYMONTH=11;BYDAY=1SU"), "{new_york}");
    let tokyo = finished("Asia/Tokyo", "20260601");
    assert!(tokyo.contains("TZOFFSETTO:+0900"));
    assert!(!tokyo.contains("DAYLIGHT"));
}

#[test]
fn names_of_other_programs_are_understood() {
    let berlin = zone("Europe/Berlin");
    assert_eq!(zone("W. Europe Standard Time"), berlin);
    assert_eq!(zone("/citadel.org/20190914_1/Europe/Berlin"), berlin);
    assert_eq!(zone("Nowhere/Land"), None);
    let all = include_str!("windows_zones.txt").lines();
    assert!(
        all.filter_map(|line| line.split_once('='))
            .all(|(name, _)| zone(name).is_some())
    );
}

#[test]
fn nine_in_the_morning_is_another_moment_after_the_clocks_change() {
    let at = |day: &str| {
        let local = super::time::parse_local(&format!("{day}T09:00:00")).unwrap();
        When::build(local, Some("Europe/Berlin"), false).instant()
    };
    assert_eq!(at("2026-03-29") - at("2026-03-28"), 23 * 3600);
    assert_eq!(at("2026-10-25") - at("2026-10-24"), 25 * 3600);
}

#[test]
fn every_zone_is_described_as_by_a_search_day_by_day() {
    let days = |tz: Tz, year: i32| {
        let start = NaiveDate::from_ymd_opt(year, 1, 1).unwrap();
        let start = start.and_hms_opt(0, 0, 0).unwrap().and_utc().timestamp();
        let next = NaiveDate::from_ymd_opt(year + 1, 1, 1).unwrap();
        let end = next.and_hms_opt(0, 0, 0).unwrap().and_utc().timestamp();
        let steps = (start..end).step_by(86_400);
        steps
            .filter(|at| offset_at(tz, *at) != offset_at(tz, at + 86_400))
            .count()
    };
    for tz in chrono_tz::TZ_VARIANTS {
        for year in 2000..2035 {
            assert_eq!(turns(tz, year).len(), days(tz, year), "{tz} {year}");
        }
    }
}
