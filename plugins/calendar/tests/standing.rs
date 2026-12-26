use crate::common::*;
use acloud::Result;
use acloud::http::Method;
use acloud::serde_json::{Value, json};
use calendar::api::dates::{self, Changes, Planned, Repeat, Span, Standing};

const MARCH: i64 = 1_803_859_200;
const APRIL: i64 = 1_806_537_600;
const CHAT: &str = "chat";
const CARA: &str = "cara@outside.example";

fn wanted() -> Planned {
    Planned {
        key: "m1".to_owned(),
        title: "Planning".to_owned(),
        text: "What comes next".to_owned(),
        place: "Room 7".to_owned(),
        time_zone: "Europe/Berlin".to_owned(),
        start: "2027-03-02T09:00:00".to_owned(),
        end: "2027-03-02T10:00:00".to_owned(),
        repeat: Repeat::Weekly,
        guests: vec![BEN.0.to_owned()],
    }
}

fn nothing() -> Changes {
    Changes {
        title: None,
        text: None,
        place: None,
        when: None,
        repeat: None,
        guests: None,
    }
}

fn span(start: &str, end: &str) -> Option<Span> {
    Some(Span {
        start: start.to_owned(),
        end: end.to_owned(),
        time_zone: "Europe/Berlin".to_owned(),
    })
}

impl World {
    fn planned() -> Self {
        let mut w = Self::new();
        w.app.called_by(CHAT);
        let made = w.app.run(|| dates::plan(CHAT.to_owned(), wanted()));
        made.unwrap();
        w
    }

    fn meeting(&mut self, app: &str) -> Result<Option<Standing>> {
        self.app.called_by(app);
        self.app
            .run(|| dates::meeting(app.to_owned(), "m1".to_owned()))
    }

    fn now(&mut self) -> Standing {
        self.meeting(CHAT).unwrap().unwrap()
    }

    fn alter(&mut self, wanted: Changes) -> Result<bool> {
        self.app.called_by(CHAT);
        self.app
            .run(|| dates::change(CHAT.to_owned(), "m1".to_owned(), wanted))
    }

    fn reshape(&mut self, event: &Value, patch: Value, rules: &Value) {
        let input = json!({
            "calendarId": event["calendarId"], "uid": event["uid"], "scope": "all",
            "recurrenceId": null, "patch": patch, "recurrenceRules": rules, "moveTo": null,
            "expectedSequence": event["sequence"]
        });
        self.call(Method::Put, "/events", &input);
    }

    fn event(&mut self) -> Value {
        self.events(MARCH, APRIL)[0].clone()
    }
}

#[test]
fn a_planned_meeting_is_read_as_it_was_planned() {
    let mut w = World::planned();

    let seen = w.now();

    assert!(seen.now == wanted(), "{:?}", seen.now.guests);
    assert!(!seen.own_rhythm && !seen.whole_day && seen.others.is_empty());
    assert!(w.meeting("projects").unwrap().is_none());
    assert!(
        w.app
            .run(|| dates::change("projects".to_owned(), "m1".to_owned(), nothing()))
            .is_ok_and(|was| !was)
    );
}

#[test]
fn only_what_is_sent_changes() {
    let mut w = World::planned();
    let before = w.event();
    assert!(w.alter(nothing()).unwrap());
    assert_eq!(w.event(), before);

    w.alter(Changes {
        title: Some("Later".to_owned()),
        ..nothing()
    })
    .unwrap();
    w.alter(Changes {
        when: span("2027-03-04T14:00:00", "2027-03-04T14:30:00"),
        ..nothing()
    })
    .unwrap();
    w.alter(Changes {
        guests: Some(vec![MIA.0.to_owned()]),
        ..nothing()
    })
    .unwrap();

    let now = w.now().now;
    assert_eq!(
        (now.title.as_str(), now.text.as_str(), now.place.as_str()),
        ("Later", "What comes next", "Room 7")
    );
    assert_eq!(
        (now.start.as_str(), now.end.as_str()),
        ("2027-03-04T14:00:00", "2027-03-04T14:30:00")
    );
    assert_eq!(now.guests, [MIA.0]);
    assert!(now.repeat == Repeat::Weekly);
    w.alter(Changes {
        repeat: Some(Repeat::Never),
        ..nothing()
    })
    .unwrap();
    assert_eq!(w.event()["recurrenceRules"], json!([]));
}

#[test]
fn what_an_app_cannot_say_is_named_and_stays() {
    let mut w = World::planned();
    let event = w.event();
    let mut people = event["participants"].clone();
    people[CARA] = person("Cara", CARA, "attendee");
    w.change(
        &event,
        "all",
        None,
        json!({"participants": people, "description": "Bold", "richDescription": "<b>Bold</b>"}),
    );
    let event = w.event();
    let every_other = json!([{"frequency": "weekly", "interval": 2, "count": 5}]);
    w.reshape(
        &event,
        json!({"showWithoutTime": true, "start": "2027-03-02T00:00:00", "duration": "P1D"}),
        &every_other,
    );

    let seen = w.now();
    assert!(seen.own_rhythm && seen.whole_day);
    assert_eq!(
        (seen.now.start.as_str(), seen.now.end.as_str()),
        ("2027-03-02T00:00:00", "2027-03-03T00:00:00")
    );
    assert_eq!(
        (seen.others.len(), seen.others[0].address.as_str()),
        (1, CARA)
    );

    w.alter(Changes {
        title: Some("Later".to_owned()),
        when: span("2027-03-09T00:00:00", "2027-03-11T00:00:00"),
        guests: Some(vec![]),
        ..nothing()
    })
    .unwrap();
    let event = w.event();
    assert_eq!(
        (&event["showWithoutTime"], &event["duration"]),
        (&json!(true), &json!("P2D"))
    );
    assert_eq!(
        (
            &event["recurrenceRules"][0]["interval"],
            &event["recurrenceRules"][0]["count"]
        ),
        (&json!(2), &json!(5))
    );
    assert_eq!(event["richDescription"], "<b>Bold</b>");
    assert!(event["participants"].get(CARA).is_some());
    assert!(event["participants"].get(BEN.0).is_none());

    w.alter(Changes {
        text: Some("Plain".to_owned()),
        ..nothing()
    })
    .unwrap();
    assert_eq!(w.event()["richDescription"], json!(null));
}

#[test]
fn a_weekly_event_of_the_calendar_itself_is_a_plain_rhythm() {
    let mut w = World::planned();
    let event = w.event();
    let own_day = json!([{"frequency": "weekly", "interval": 1, "byDay": [{"day": "tu"}]}]);
    w.reshape(&event, json!({}), &own_day);

    let seen = w.now();

    assert!(!seen.own_rhythm && seen.now.repeat == Repeat::Weekly);
}

#[test]
fn a_meeting_over_the_change_of_clocks_ends_when_it_ends() {
    let mut w = World::planned();
    w.alter(Changes {
        when: span("2027-03-28T01:00:00", "2027-03-28T04:00:00"),
        ..nothing()
    })
    .unwrap();

    assert_eq!(w.event()["duration"], "PT2H");
    assert_eq!(w.now().now.end, "2027-03-28T04:00:00");
}

#[test]
fn a_guest_learns_nothing_and_changes_nothing() {
    let mut w = World::planned();
    let own = w.own();
    w.share(&own, "edit");
    w.act(BEN);

    assert!(w.meeting(CHAT).is_err());
    assert!(
        w.alter(Changes {
            title: Some("Mine".to_owned()),
            ..nothing()
        })
        .is_err()
    );
}
