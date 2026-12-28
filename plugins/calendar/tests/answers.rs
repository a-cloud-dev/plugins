use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

use crate::common::*;

const MARCH: i64 = 1_803_859_200;
const APRIL: i64 = 1_806_537_600;
const FIRST: &str = "2027-03-02T09:00:00";
const SECOND: &str = "2027-03-03T09:00:00";
const THIRD: &str = "2027-03-04T09:00:00";

impl World {
    fn meeting_of(&mut self, who: (&str, &str)) -> Value {
        self.act(who);
        self.events(MARCH, APRIL)[0].clone()
    }

    fn answers_one(&mut self, at: &str, status: &str) {
        let copy = self.meeting_of(BEN);
        let said = json!({"calendarId": copy["calendarId"], "uid": copy["uid"], "status": status, "recurrenceId": at});
        self.call(Method::Post, "/events/answer", &said);
    }

    fn said_on(&mut self, at: &str) -> [String; 2] {
        [ANNA, BEN].map(|who| {
            let event = self.meeting_of(who);
            let single = &event["recurrenceOverrides"][at]["participants"];
            let people = if single.is_null() {
                &event["participants"]
            } else {
                single
            };
            let status = &people["ben"]["participationStatus"];
            status.as_str().unwrap_or_default().to_owned()
        })
    }

    fn deletes(&mut self, scope: &str, at: &str) {
        let event = self.meeting_of(ANNA);
        let wanted = json!({"calendarId": event["calendarId"], "uid": event["uid"], "scope": scope, "recurrenceId": at, "expectedSequence": event["sequence"]});
        self.call(Method::Post, "/events/delete", &wanted);
    }
}

fn answered_once() -> World {
    let mut w = World::new();
    let own = w.own();
    let mut wanted = with_guests(&mut w, "Planning", &[BEN.0]);
    wanted["guestsMayChange"] = json!(true);
    w.create(&own, wanted, daily(5));
    w.answers_one(FIRST, "tentative");
    assert_eq!(w.said_on(FIRST), ["tentative"; 2]);
    w
}

#[test]
fn an_answer_stays_when_a_guest_moves_another_date() {
    let mut w = answered_once();
    let copy = w.meeting_of(BEN);
    w.change(
        &copy,
        "this",
        Some(SECOND),
        json!({"start": "2027-03-03T11:00:00"}),
    );
    assert_eq!(w.said_on(FIRST), ["tentative"; 2]);
}

#[test]
fn an_answer_stays_when_the_organizer_deletes_other_dates() {
    for scope in ["this", "following"] {
        let mut w = answered_once();
        w.deletes(scope, THIRD);
        assert_eq!(w.said_on(FIRST), ["tentative"; 2], "{scope}");
    }
}

#[test]
fn only_the_date_that_was_moved_is_asked_about_again() {
    let mut w = answered_once();
    w.answers_one(SECOND, "accepted");
    let event = w.meeting_of(ANNA);
    w.change(
        &event,
        "this",
        Some(SECOND),
        json!({"start": "2027-03-03T11:00:00"}),
    );
    assert_eq!(w.said_on(FIRST), ["tentative"; 2]);
    assert_eq!(w.said_on(SECOND), ["needs-action"; 2]);
}

#[test]
fn a_date_with_a_title_of_its_own_asks_nobody_again() {
    let mut w = answered_once();
    let event = w.meeting_of(ANNA);
    w.change(&event, "this", Some(SECOND), json!({"title": "Plans"}));
    assert_eq!(w.said_on(FIRST), ["tentative"; 2]);
}

#[test]
fn a_series_at_another_time_or_with_more_dates_asks_again_about_every_date() {
    let mut w = answered_once();
    let event = w.meeting_of(ANNA);
    w.change(&event, "all", None, json!({"duration": "PT2H"}));
    assert_eq!(w.said_on(FIRST), ["needs-action"; 2]);

    let mut w = answered_once();
    let event = w.meeting_of(ANNA);
    let longer = json!({
        "calendarId": event["calendarId"], "uid": event["uid"], "scope": "all", "recurrenceId": null,
        "patch": {}, "recurrenceRules": daily(9), "moveTo": null, "expectedSequence": event["sequence"]
    });
    w.call(Method::Put, "/events", &longer);
    assert_eq!(w.said_on(FIRST), ["needs-action"; 2]);
}

#[test]
fn an_answer_is_back_when_a_deleted_date_is_taken_back() {
    let mut w = answered_once();
    let event = w.meeting_of(ANNA);
    let wanted = json!({"calendarId": event["calendarId"], "uid": event["uid"], "scope": "this", "recurrenceId": THIRD, "expectedSequence": event["sequence"]});
    let done = w.call(Method::Post, "/events/delete", &wanted);
    assert!(matches!(w.undo(&done), Answer::Data(_)));
    assert_eq!(w.said_on(FIRST), ["tentative"; 2]);
}
