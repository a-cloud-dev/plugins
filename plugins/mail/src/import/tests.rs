use std::io::BufReader;

use acloud::prelude::*;

use super::cut::Cutter;
use super::hints::{Hints, read};
use super::moments;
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

const LINE: &str = "From 1@xxx Tue Jan 03 09:00:00 +0000 2023";

fn day_of(received: &str, own: &str, line: &str) -> Option<String> {
    let head = format!("{received}Subject: x\r\n\r\n");
    let now = Timestamp::from_unix_seconds(1_798_416_000);
    let found = moments::read(head.as_bytes(), crate::mime::moment(own), line, now);
    found.map(|at| at.to_string()[..16].to_owned())
}

fn is_at(found: Option<String>, wanted: &str) {
    assert_eq!(found.as_deref(), Some(wanted));
}

#[test]
fn the_uppermost_received_line_says_when_a_message_came() {
    let lines = "Received: from b by a\r\n (tls); Mon, 2 Jan 2023 12:00:00 +0000 (UTC)\r\n\
                 Received: from c by b; Sun, 1 Jan 2023 08:00:00 +0000\r\n";
    is_at(
        day_of(lines, "Sun, 1 Jan 2023 07:00:00 +0000", LINE),
        "2023-01-02T12:00",
    );
}

#[test]
fn without_a_received_line_the_own_date_counts() {
    let own = "Mon, 2 Jan 2023 15:04:05 +0000";
    is_at(
        day_of("", own, "From - Mon Dec 28 01:00:00 2026"),
        "2023-01-02T15:04",
    );
    is_at(
        day_of("Received: from b by a\r\n", own, LINE),
        "2023-01-02T15:04",
    );
}

#[test]
fn the_line_of_the_file_counts_when_nothing_else_does() {
    is_at(day_of("", "", LINE), "2023-01-03T09:00");
    is_at(
        day_of("", "soon", "From - Tue Jan  3 09:00:00 2023"),
        "2023-01-03T09:00",
    );
    assert_eq!(day_of("", "", "From someone"), None);
}

#[test]
fn a_clock_before_1980_or_ahead_of_today_is_not_believed() {
    let ahead = "Received: from b by a; Sat, 2 Jan 2038 15:04:05 +0000\r\n";
    is_at(
        day_of("", "Thu, 1 Jan 1970 00:00:09 +0000", LINE),
        "2023-01-03T09:00",
    );
    is_at(
        day_of(ahead, "Mon, 2 Jan 2023 15:04:05 +0000", LINE),
        "2023-01-02T15:04",
    );
    assert_eq!(
        day_of("", "Sat, 2 Jan 2038 15:04:05 +0000", "From someone"),
        None
    );
}

#[test]
fn an_own_date_over_a_day_after_the_line_of_the_file_is_wrong() {
    is_at(
        day_of("", "Thu, 5 Jan 2023 09:00:00 +0000", LINE),
        "2023-01-03T09:00",
    );
    is_at(
        day_of("", "Tue, 3 Jan 2023 20:00:00 +0000", LINE),
        "2023-01-03T20:00",
    );
}
