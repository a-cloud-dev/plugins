#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use acloud::collections::Key;
use acloud::http::Method;
use acloud::pages::{Answer, FileSource};
use acloud::serde_json::json;
use common::*;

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
    let stand_ins = w.app.stand_ins();
    let (bytes, is_kept) = stand_ins.blob(id).unwrap();
    let text = String::from_utf8_lossy(bytes).replace("\r\n ", "");
    assert!(is_kept);
    assert!(text.contains("SUMMARY:Imported"));
    assert!(stand_ins.calendars.was_quiet(&Key::new(&own, "one")));
}
