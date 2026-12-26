use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

use super::scheduling::*;
use crate::common::{ANNA, BEN, MIA, World};

const SECOND: &str = "2027-06-03T09:00:00";
const ON_SECOND: &str = "RECURRENCE-ID:20270603T090000Z";

fn series(uid: &str, organizer: &str, guests: &[&str]) -> String {
    planned(uid, organizer, guests)
        .replace("SUMMARY:", "RRULE:FREQ=DAILY;COUNT=5\r\nSUMMARY:")
        .replace("DTEND:20270602T090000Z", "DTEND:20270602T100000Z")
}

fn on_second(data: &str) -> String {
    let single = data.split("BEGIN:VEVENT").skip(1);
    let mut own = single.filter(|node| node.contains(ON_SECOND));
    own.next().unwrap_or_default().to_owned()
}

fn whole(data: &str) -> String {
    let mut all = data.split("BEGIN:VEVENT").skip(1);
    all.find(|node| !node.contains("RECURRENCE-ID"))
        .unwrap()
        .to_owned()
}

fn with_second(data: &str, address: &str, status: &str) -> String {
    let own = whole(data)
        .lines()
        .filter(|line| !line.starts_with("RRULE") && !line.starts_with("END:VCALENDAR"))
        .map(|line| match line.split_once(':') {
            Some(("DTSTART", _)) => format!("{ON_SECOND}\r\nDTSTART:20270603T090000Z\r\n"),
            Some(("DTEND", _)) => "DTEND:20270603T100000Z\r\n".to_owned(),
            _ => format!("{line}\r\n"),
        })
        .collect::<String>();
    let own = answered(&own, address, status);
    data.replace(
        "END:VCALENDAR",
        &format!("BEGIN:VEVENT{own}END:VCALENDAR")
            .replace("BEGIN:VEVENT\r\n\r\n", "BEGIN:VEVENT\r\n"),
    )
}

impl World {
    fn say(&mut self, who: (&str, &str), uid: &str, more: Value) -> Answer {
        let mut said = json!({"calendarId": self.calendar_of(who), "uid": uid, "note": ""});
        for (name, value) in more.as_object().unwrap() {
            said[name] = value.clone();
        }
        self.visit(Method::Post, "/events/answer", &said)
    }
}

#[test]
fn a_guest_declines_one_date_and_the_organizer_sees_only_that() {
    let mut w = with_addresses();
    w.save(ANNA, "plan", &series("plan", ANNAS, &[BENS, MIAS]));
    w.told();

    let no = json!({"status": "declined", "note": "Dentist", "recurrenceId": SECOND});
    assert!(matches!(w.say(BEN, "plan", no), Answer::Data(_)));

    for who in [ANNA, BEN] {
        let held = w.held(who, "plan");
        assert_eq!(status_of(&on_second(&held), BENS), "DECLINED");
        assert_eq!(status_of(&whole(&held), BENS), "NEEDS-ACTION");
        assert_eq!(status_of(&on_second(&held), MIAS), "NEEDS-ACTION");
        assert_eq!(held.matches("Dentist").count(), 1);
    }
    assert_eq!(w.told(), [[ANNA.0]]);

    let named = w.held(ANNA, "plan").replace("SUMMARY:Event", "SUMMARY:Our");
    w.save(ANNA, "plan", &named);
    let held = w.held(BEN, "plan");
    assert_eq!(status_of(&on_second(&held), BENS), "DECLINED");
    assert!(!w.held(MIA, "plan").contains("Dentist"));

    let yes = json!({"status": "accepted"});
    assert!(matches!(w.say(BEN, "plan", yes), Answer::Data(_)));
    let held = w.held(ANNA, "plan");
    assert_eq!(status_of(&on_second(&held), BENS), "ACCEPTED");
    assert_eq!(status_of(&whole(&held), BENS), "ACCEPTED");
}

#[test]
fn a_date_that_is_not_in_the_series_cannot_be_answered() {
    let mut w = with_addresses();
    w.save(ANNA, "plan", &series("plan", ANNAS, &[BENS]));
    for wrong in ["2027-06-09T09:00:00", "2027-06-03T10:00:00", "soon"] {
        let no = json!({"status": "declined", "recurrenceId": wrong});
        assert!(!matches!(w.say(BEN, "plan", no), Answer::Data(_)));
    }
    assert!(!w.held(ANNA, "plan").contains("DECLINED"));
}

#[test]
fn another_time_for_one_date_reaches_the_organizer_on_that_date() {
    let mut w = with_addresses();
    w.save(ANNA, "plan", &series("plan", ANNAS, &[BENS]));
    let other = json!({"start": 1_812_020_400, "end": 1_812_024_000});
    let maybe = json!({"status": "tentative", "recurrenceId": SECOND, "proposed": other});
    assert!(matches!(w.say(BEN, "plan", maybe), Answer::Data(_)));
    let held = w.held(ANNA, "plan");
    assert!(on_second(&held).contains("X-ACLOUD-PROPOSED"));
    assert!(!whole(&held).contains("X-ACLOUD-PROPOSED"));
}

#[test]
fn a_phone_answers_one_date_and_deleting_one_declines_it() {
    let mut w = with_addresses();
    w.save(ANNA, "plan", &series("plan", ANNAS, &[BENS]));
    w.answer(BEN, "plan", BENS, "ACCEPTED");
    w.told();

    let copy = w.held(BEN, "plan");
    w.save(BEN, "plan", &with_second(&copy, BENS, "TENTATIVE"));
    let held = w.held(ANNA, "plan");
    assert_eq!(status_of(&on_second(&held), BENS), "TENTATIVE");
    assert_eq!(status_of(&whole(&held), BENS), "ACCEPTED");
    assert_eq!(w.told(), [[ANNA.0]]);

    let off = copy.replace("SUMMARY:", "EXDATE:20270603T090000Z\r\nSUMMARY:");
    w.save(BEN, "plan", &off);
    let held = w.held(ANNA, "plan");
    assert_eq!(status_of(&on_second(&held), BENS), "DECLINED");
    assert_eq!(status_of(&whole(&held), BENS), "ACCEPTED");

    w.told();
    w.save(BEN, "plan", &off.replace("SUMMARY:Event", "SUMMARY:My"));
    assert!(w.told().is_empty());
}

#[test]
fn an_organizer_outside_hears_of_one_date_and_a_new_version_keeps_the_answer() {
    let mut w = with_addresses();
    let invited = series("theirs", OUTSIDE, &[ANNAS]);
    w.save(ANNA, "theirs", &invited);
    w.say(ANNA, "theirs", json!({"status": "accepted"}));
    w.sent();

    let no = json!({"status": "declined", "recurrenceId": SECOND});
    assert!(matches!(w.say(ANNA, "theirs", no), Answer::Data(_)));
    let said = w.sent();
    assert_eq!(said.len(), 1);
    assert!(said[0].file.contains("METHOD:REPLY") && said[0].file.contains(ON_SECOND));
    assert_eq!(said[0].file.matches("BEGIN:VEVENT").count(), 1);
    assert_eq!(
        status_of(&said[0].file, "mailto:anna@example.org"),
        "DECLINED"
    );

    let next = invited
        .replace("VERSION:2.0", "VERSION:2.0\r\nMETHOD:REQUEST")
        .replace("SUMMARY:Event", "SEQUENCE:4\r\nSUMMARY:Better");
    assert!(w.arrives("eve@outside.example", &next));
    let held = w.held(ANNA, "theirs");
    assert!(held.contains("SUMMARY:Better"));
    let mine = "principal:principals/users/anna";
    assert_eq!(status_of(&on_second(&held), mine), "DECLINED");
    assert_eq!(status_of(&whole(&held), mine), "ACCEPTED");
}

#[test]
fn a_phone_tells_an_organizer_outside_of_one_date() {
    let mut w = with_addresses();
    w.save(ANNA, "theirs", &series("theirs", OUTSIDE, &[ANNAS]));
    w.answer(ANNA, "theirs", ANNAS, "ACCEPTED");
    w.sent();

    let copy = w.held(ANNA, "theirs");
    w.save(ANNA, "theirs", &with_second(&copy, ANNAS, "DECLINED"));
    let said = w.sent();
    assert_eq!(said.len(), 1);
    assert!(said[0].file.contains(ON_SECOND));
    assert!(said[0].file.contains("PARTSTAT=DECLINED"));

    let off = copy.replace("SUMMARY:", "EXDATE:20270604T090000Z\r\nSUMMARY:");
    w.save(ANNA, "theirs", &off);
    let said = w.sent();
    let gone = said
        .iter()
        .find(|mail| mail.file.contains("RECURRENCE-ID:20270604T090000Z"));
    assert!(gone.unwrap().file.contains("PARTSTAT=DECLINED"));
}
