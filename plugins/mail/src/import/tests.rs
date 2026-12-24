use std::io::BufReader;

use super::cut::Cutter;
use super::hints::{Hints, moment, read};
use crate::store::{ARCHIVE, INBOX, SENT, TRASH};

fn cut_from(text: &str, place: u64, buffer: usize) -> Vec<(String, String, u64)> {
    let rest = &text.as_bytes()[usize::try_from(place).unwrap()..];
    let mut cutter = Cutter::at(BufReader::with_capacity(buffer, rest), place);
    let mut found = Vec::new();
    loop {
        let mut written = Vec::new();
        let cut = cutter.next(&mut |bytes| {
            written.extend_from_slice(bytes);
            Ok(())
        });
        let Some(cut) = cut.unwrap() else {
            return found;
        };
        let text = String::from_utf8(written).unwrap();
        found.push((cut.envelope, text, cut.end));
    }
}

const BOX: &str = "From 1@xxx Mon Jan 02 15:04:05 +0000 2023\n\
Subject: One\n\nHello\n>From here on\n>>From twice\nFrom the harbour\n\nFrom now on it rains\n\n\n\
From - Tue Jan 03 09:00:00 2023\nSubject: Two\r\n\r\nBye\n";

#[test]
fn a_box_is_cut_at_its_marks_and_nowhere_else() {
    for buffer in [1, 7, 4096] {
        let found = cut_from(BOX, 0, buffer);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].0, "From 1@xxx Mon Jan 02 15:04:05 +0000 2023");
        assert_eq!(
            found[0].1,
            "Subject: One\r\n\r\nHello\r\nFrom here on\r\n>From twice\r\nFrom the harbour\r\n\r\nFrom now on it rains\r\n\r\n"
        );
        assert_eq!(found[1].1, "Subject: Two\r\n\r\nBye\r\n");
        assert_eq!(found[1].2, BOX.len() as u64);
    }
}

#[test]
fn a_box_goes_on_where_it_stopped() {
    let all = cut_from(BOX, 0, 64);
    let rest = cut_from(BOX, all[0].2, 64);
    assert_eq!(rest, all[1..]);
    assert!(cut_from(BOX, all[1].2, 64).is_empty());
}

#[test]
fn a_single_message_stays_whole() {
    let text = "Subject: Alone\n\n>From him\n\nFrom 1@xxx Mon Jan 02 15:04:05 2023\n";
    let found = cut_from(text, 0, 64);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].1, text.replace('\n', "\r\n"));
}

#[test]
fn a_line_without_an_end_is_carried_over() {
    let long = "x".repeat(200_000);
    let text = format!("From a Mon Jan 02 15:04:05 2023\nSubject: L\n\n{long}\n");
    let found = cut_from(&text, 0, 4096);
    assert_eq!(found[0].1, format!("Subject: L\r\n\r\n{long}\r\n"));
}

fn labels(line: &str) -> Hints {
    read(format!("X-Gmail-Labels: {line}\r\nSubject: x\r\n\r\n").as_bytes())
}

#[test]
fn labels_of_gmail_say_where_a_message_lay() {
    let found = labels("Inbox,Starred,Unread,Category Updates,\"Boats, big\",Work/Plans");
    assert_eq!(found.kind, Some(INBOX));
    assert!(found.flagged && !found.seen);
    assert_eq!(found.labels, ["Boats, big", "Work/Plans"]);

    let german = labels("=?UTF-8?Q?Gesendet,Ge=C3=B6ffnet,Wichtig,B=C3=BCro?=");
    assert_eq!(german.kind, Some(SENT));
    assert!(german.seen);
    assert_eq!(german.labels, ["Büro"]);

    assert_eq!(labels("Archived,Opened").kind, Some(ARCHIVE));
    assert_eq!(labels("Trash,Inbox").kind, Some(TRASH));
}

#[test]
fn marks_of_other_mail_programs_are_read() {
    let thunderbird = read(b"X-Mozilla-Status: 0007\r\nSubject: x\r\n\r\n");
    assert!(thunderbird.seen && thunderbird.answered && thunderbird.flagged);
    assert!(read(b"X-Mozilla-Status: 0009\r\n\r\n").gone);
    assert!(!read(b"Status: O\r\n\r\n").seen);
    assert!(read(b"Status: RO\r\nX-Status: AF\r\n\r\n").answered);
    assert!(read(b"Subject: x\r\n\r\n").seen);
}

#[test]
fn the_line_before_a_message_has_its_moment() {
    let at = |line: &str| moment(line).map(|found| found.to_string());
    let gmail = at("From 1@xxx Mon Jan 02 15:04:05 +0000 2023").unwrap();
    assert!(gmail.starts_with("2023-01-02T15:04:05"), "{gmail}");
    assert_eq!(at("From - Mon Jan  2 15:04:05 2023").unwrap(), gmail);
    assert_eq!(at("From someone"), None);
}
