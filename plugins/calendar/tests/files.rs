use crate::common::*;
use acloud::http::Method;
use acloud::pages::{Answer, FileSource};
use acloud::serde_json::{Value, json};

const FEED: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:one\r\nDTSTAMP:20270101T000000Z\r\nDTSTART:20270302T090000Z\r\nDTEND:20270302T100000Z\r\nSUMMARY:Imported\r\nORGANIZER:mailto:anna@example.org\r\nATTENDEE:mailto:ben@example.org\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";

#[test]
fn a_file_is_imported_once_without_inviting_anybody_and_exported() {
    let mut w = World::new();
    let own = w.own();
    let import = format!("/calendars/{own}/import");
    let first = w.call(Method::Post, &import, &json!({"text": FEED}));
    let again = w.call(Method::Post, &import, &json!({"text": FEED}));
    assert_eq!((&first["added"], &first["updated"]), (&json!(1), &json!(0)));
    assert_eq!((&again["added"], &again["updated"]), (&json!(0), &json!(1)));

    let answer = w.visit(Method::Get, &format!("/calendars/{own}/export"), &json!({}));
    let Answer::Page(screen) = answer else {
        panic!("not a page: {answer:?}");
    };
    let file = &screen.files[0];
    let FileSource::Blob(id) = &file.source else {
        panic!("not a blob");
    };
    assert!(w.told_nobody());
    let stand_ins = w.app.stand_ins();
    let (bytes, is_kept) = stand_ins.blob(id).unwrap();
    let text = String::from_utf8_lossy(bytes).replace("\r\n ", "");
    assert!(is_kept);
    assert!(text.contains("SUMMARY:Imported"));
    assert!(!text.contains("SCHEDULE-AGENT"));
}

#[test]
fn a_file_from_the_device_is_read_as_text_and_a_missing_one_refused() {
    let mut w = World::new();
    w.app
        .stand_ins()
        .attach("club.ics", "text/calendar", FEED.as_bytes());
    let read = w.call(Method::Post, "/import/text", &json!({}));
    assert_eq!(read, json!(FEED));
    assert!(World::new().refused(Method::Post, "/import/text", &json!({})));
}

fn zones_of(tzid: &str) -> (Value, Value) {
    let mut w = World::new();
    let own = w.own();
    let text = format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:z\r\nDTSTAMP:20270101T000000Z\r\nDTSTART;TZID={tzid}:20270302T090000\r\nDTEND;TZID={tzid}:20270302T100000\r\nSUMMARY:Planning\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n"
    );
    let done = w.call(
        Method::Post,
        &format!("/calendars/{own}/import"),
        &json!({"text": text}),
    );
    assert_eq!(done["added"], 1);
    let event = &w.events(1_803_859_200, 1_806_537_600)[0];
    (event["timeZone"].clone(), event["start"].clone())
}

#[test]
fn zones_of_other_programs_reach_the_page_by_their_usual_name() {
    let start = json!("2027-03-02T09:00:00");
    let berlin = (json!("Europe/Berlin"), start.clone());
    assert_eq!(zones_of("W. Europe Standard Time"), berlin);
    assert_eq!(zones_of("/example.org/1/Europe/Berlin"), berlin);
    assert_eq!(zones_of("Mars/Base"), (Value::Null, start));
}

#[test]
fn all_own_calendars_come_in_one_file_with_names_of_their_own() {
    let mut w = World::new();
    let own = w.own();
    w.create(&own, fields("Review", "2027-03-02T09:00:00"), json!([]));
    for _ in 0..2 {
        let wanted = json!({"name": "Club", "color": "#3a7bd5"});
        w.call(Method::Post, "/calendars", &wanted);
    }
    let Answer::Page(screen) = w.visit(Method::Get, "/export", &json!({})) else {
        panic!("not a page");
    };
    let FileSource::Blob(id) = &screen.files[0].source else {
        panic!("not a blob");
    };
    let stand_ins = w.app.stand_ins();
    let (bytes, _) = stand_ins.blob(id).unwrap();
    let text = String::from_utf8_lossy(bytes);
    assert!(bytes.starts_with(b"PK"));
    assert!(text.contains("SUMMARY:Review"));
    assert_eq!(text.matches("Club.ics").count(), 2);
    assert_eq!(text.matches("Club (2).ics").count(), 2);
}
