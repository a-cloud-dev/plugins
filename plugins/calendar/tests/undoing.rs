use crate::common::*;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, from_str, json};

const MARCH: i64 = 1_803_859_200;
const APRIL: i64 = 1_806_537_600;

impl World {
    fn undone(&mut self, change: &Value) -> Value {
        let Answer::Data(answer) = self.undo(change) else {
            panic!("not undone")
        };
        let answer: Value = from_str(&answer).unwrap();
        assert_eq!(answer["status"], "done");
        answer
    }

    fn only_start(&mut self) -> String {
        let all = self.events(MARCH, APRIL);
        assert_eq!(all.len(), 1);
        all[0]["start"].as_str().unwrap().to_owned()
    }
}

#[test]
fn several_changes_of_one_event_are_undone_and_done_again_one_after_the_other() {
    let mut w = World::new();
    let own = w.own();
    let made = w.create(&own, fields("Review", "2027-03-02T09:00:00"), json!([]));
    let starts = [
        "2027-03-02T10:00:00",
        "2027-03-02T11:00:00",
        "2027-03-02T12:00:00",
    ];
    let done: Vec<Value> = starts
        .iter()
        .map(|start| {
            let now = w.events(MARCH, APRIL)[0].clone();
            w.change(&now, "all", None, json!({ "start": start }))
        })
        .collect();

    let mut back = Vec::new();
    for (change, start) in done
        .iter()
        .rev()
        .zip([starts[1], starts[0], "2027-03-02T09:00:00"])
    {
        back.push(w.undone(change));
        assert_eq!(w.only_start(), start);
    }
    for (change, start) in back.iter().rev().zip(starts) {
        w.undone(change);
        assert_eq!(w.only_start(), start);
    }
    assert_eq!(made["title"], "Review");
}

#[test]
fn a_change_before_a_deletion_is_undone_after_it() {
    let mut w = World::new();
    let own = w.own();
    let made = w.create(&own, fields("Review", "2027-03-02T09:00:00"), json!([]));
    let moved = w.change(&made, "all", None, json!({"start": "2027-03-02T10:00:00"}));
    let now = w.events(MARCH, APRIL)[0].clone();
    let gone = json!({
        "calendarId": own, "uid": now["uid"], "scope": "all", "recurrenceId": null,
        "expectedSequence": now["sequence"]
    });
    let deleted = w.call(Method::Post, "/events/delete", &gone);

    w.undone(&deleted);
    w.undone(&moved);

    assert_eq!(w.only_start(), "2027-03-02T09:00:00");
}

#[test]
fn a_change_of_somebody_else_in_between_still_stops_the_undo() {
    let mut w = World::new();
    let own = w.own();
    let made = w.create(&own, fields("Review", "2027-03-02T09:00:00"), json!([]));
    let first = w.change(&made, "all", None, json!({"start": "2027-03-02T10:00:00"}));
    let now = w.events(MARCH, APRIL)[0].clone();
    w.change(&now, "all", None, json!({"title": "Other"}));
    let now = w.events(MARCH, APRIL)[0].clone();
    let last = w.change(&now, "all", None, json!({"start": "2027-03-02T11:00:00"}));

    w.undone(&last);
    let Answer::Data(answer) = w.undo(&first) else {
        panic!("no answer")
    };

    let answer: Value = from_str(&answer).unwrap();
    assert_eq!(answer["status"], "stale");
    assert_eq!(w.only_start(), "2027-03-02T10:00:00");
}
