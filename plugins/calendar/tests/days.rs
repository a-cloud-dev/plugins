use crate::common::*;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

const MARCH: i64 = 1_803_859_200;
const APRIL: i64 = 1_806_537_600;
const DAY: i64 = 86_400;
const FOURTH: i64 = 1_804_118_400;
const CARA: &str = "cara@outside.example";

impl World {
    fn whole_day(&mut self, guests: &[&str]) -> Value {
        let own = self.own();
        let mut wanted = with_guests(self, "Fair", guests);
        wanted["start"] = json!("2027-03-02T00:00:00");
        wanted["duration"] = json!("P2D");
        wanted["showWithoutTime"] = json!(true);
        wanted["timeZone"] = Value::Null;
        self.create(&own, wanted, json!([]))
    }

    fn wish(&mut self, who: (&str, &str), start: i64, end: i64) -> Answer {
        self.act(who);
        let copy = self.events(MARCH, APRIL)[0].clone();
        let said = json!({
            "calendarId": copy["calendarId"], "uid": copy["uid"], "status": "tentative",
            "proposed": {"start": start, "end": end},
        });
        self.visit(Method::Post, "/events/answer", &said)
    }

    fn wished_by(&mut self, guest: &str) -> Value {
        self.act(ANNA);
        self.events(MARCH, APRIL)[0]["participants"][guest]["proposed"].clone()
    }
}

#[test]
fn other_days_reach_the_organizer_and_never_a_time_within_a_day() {
    let mut w = World::new();
    w.whole_day(&[BEN.0]);
    let wrong = w.wish(BEN, FOURTH + 3600, FOURTH + DAY);
    assert!(!matches!(wrong, Answer::Data(_)));
    assert_eq!(w.wished_by(BEN.0), Value::Null);

    let right = w.wish(BEN, FOURTH, FOURTH + 2 * DAY);
    assert!(matches!(right, Answer::Data(_)));
    let wanted = json!({"start": FOURTH, "end": FOURTH + 2 * DAY});
    assert_eq!(w.wished_by(BEN.0), wanted);
}

#[test]
fn an_organizer_outside_reads_the_days_without_a_time() {
    let mut w = World::new();
    w.app.stand_ins().confirm_address(BEN.0, "ben@example.org");
    let text = [
        "BEGIN:VCALENDAR",
        "VERSION:2.0",
        "PRODID:-//probe//EN",
        "BEGIN:VEVENT",
        "UID:theirs",
        "DTSTAMP:20270301T080000Z",
        "DTSTART;VALUE=DATE:20270302",
        "DTEND;VALUE=DATE:20270304",
        "SUMMARY:Fair",
        "ORGANIZER:mailto:eve@outside.example",
        "ATTENDEE;PARTSTAT=NEEDS-ACTION:mailto:ben@example.org",
        "END:VEVENT",
        "END:VCALENDAR",
        "",
    ];
    w.act(BEN);
    let place = "/remote.php/dav/calendars/ben/personal/theirs.ics";
    let kind = [("content-type", "text/calendar")];
    assert_eq!(w.dav("PUT", place, &kind, &text.join("\r\n")).status, 201);
    w.sent();
    let said = w.wish(BEN, FOURTH, FOURTH + 2 * DAY);
    assert!(matches!(said, Answer::Data(_)));
    let mail = w.sent().remove(0).text;
    let wanted = "Another time is proposed: Thursday, March 4, 2027 – Friday, March 5, 2027\n";
    assert!(mail.contains(wanted), "{mail}");
}

#[test]
fn another_program_proposes_days_for_days_and_times_for_times() {
    let days = "DTSTART;VALUE=DATE:20270304\r\nDTEND;VALUE=DATE:20270306";
    let time = "DTSTART:20270304T150000Z\r\nDTEND:20270304T160000Z";
    let counter = |made: &Value, when: &str| {
        let uid = made["uid"].as_str().unwrap();
        format!(
            "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nMETHOD:COUNTER\r\nBEGIN:VEVENT\r\nUID:{uid}\r\nSEQUENCE:0\r\n{when}\r\nORGANIZER:mailto:anna@example.org\r\nATTENDEE:mailto:{CARA}\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n"
        )
    };
    let mut w = World::new();
    let made = w.whole_day(&[CARA]);
    w.sent();
    assert!(!w.arrives(CARA, &counter(&made, time)));
    let odd = "ATTENDEE;PARTSTAT=TENTATIVE;X-ACLOUD-PROPOSED=20270304T150000Z/20270305T150000Z:";
    let odd = counter(&made, "DTSTART;VALUE=DATE:20270302")
        .replace("COUNTER", "REPLY")
        .replace("ATTENDEE:", odd);
    assert!(!w.arrives(CARA, &odd));
    assert!(w.arrives(CARA, &counter(&made, days)));
    let wanted = json!({"start": FOURTH, "end": FOURTH + 2 * DAY});
    assert_eq!(w.wished_by(CARA), wanted);

    let mut w = World::new();
    let own = w.own();
    let meeting = with_guests(&mut w, "Planning", &[CARA]);
    let made = w.create(&own, meeting, json!([]));
    w.sent();
    assert!(!w.arrives(CARA, &counter(&made, days)));
    assert!(w.arrives(CARA, &counter(&made, time)));
}
