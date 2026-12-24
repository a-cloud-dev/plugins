use crate::common::*;
use crate::dav::event;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

impl World {
    fn wants(&mut self, calendar: &str, added: bool, changed: bool, removed: bool) -> Answer {
        let wanted =
            json!({"added": added, "changed": changed, "removed": removed, "answered": true});
        self.visit(
            Method::Put,
            &format!("/calendars/{calendar}/watched"),
            &wanted,
        )
    }

    fn heard(&mut self) -> Vec<String> {
        let told = std::mem::take(&mut self.app.stand_ins().notifications);
        told.into_iter()
            .map(|(people, what)| {
                let words: Vec<&str> = what.arguments.iter().map(|(_, word)| &**word).collect();
                format!("{} {}: {}", people.join(","), what.kind, words.join(" / "))
            })
            .collect()
    }

    fn remove(&mut self, event: &Value) {
        let input = json!({
            "calendarId": event["calendarId"], "uid": event["uid"], "scope": "all",
            "recurrenceId": null, "expectedSequence": event["sequence"]
        });
        self.call(Method::Post, "/events/delete", &input);
    }
}

#[test]
fn whoever_asked_hears_what_others_do_in_a_shared_calendar() {
    let mut w = World::new();
    let own = w.own();
    w.share(&own, "view");
    let made = w.create(&own, fields("Quiet", "2027-03-02T09:00:00"), json!([]));
    assert!(w.heard().is_empty(), "nobody asked yet");

    w.act(BEN);
    assert!(matches!(w.wants(&own, true, false, true), Answer::Done));
    let kept = w.read(&format!("/calendars/{own}/watched"));
    assert_eq!(kept["added"], true);
    assert_eq!(kept["changed"], false);
    assert_eq!(kept["answered"], false, "answers reach only the owner");

    w.act(ANNA);
    let next = w.create(&own, fields("Choir", "2027-03-03T09:00:00"), json!([]));
    let to_ben =
        |kind: &str, title: &str| format!("{} {kind}: Anna Berg / {title} / Personal", BEN.0);
    assert_eq!(w.heard(), [to_ben("added", "Choir")]);
    w.change(&next, "all", None, json!({"title": "Choir at ten"}));
    assert!(w.heard().is_empty(), "changes were not asked for");
    w.remove(&made);
    assert_eq!(w.heard(), [to_ben("removed", "Quiet")]);
}

#[test]
fn nobody_hears_of_an_event_they_may_not_see() {
    let mut w = World::new();
    let own = w.own();
    w.share(&own, "view");
    w.act(BEN);
    w.wants(&own, true, true, true);
    w.act(ANNA);
    let hidden = event("hidden", "20270302T090000Z", "CLASS:PRIVATE\r\n");
    assert_eq!(w.put("hidden.ics", &hidden).status, 201);
    assert!(w.heard().is_empty(), "a private event");

    w.share(&own, "busy");
    w.create(&own, fields("Surprise", "2027-03-03T09:00:00"), json!([]));
    assert!(w.heard().is_empty(), "only free and busy");
    w.act(BEN);
    assert!(!matches!(w.wants(&own, true, true, true), Answer::Done));
}

#[test]
fn the_owner_hears_what_others_write_until_they_do_not_want_to() {
    let mut w = World::new();
    let own = w.own();
    w.share(&own, "edit");
    w.act(BEN);
    let made = w.create(&own, fields("From Ben", "2027-03-02T09:00:00"), json!([]));
    let told = |kind: &str| format!("{} {kind}: Ben Holt / From Ben / Personal", ANNA.0);
    assert_eq!(w.heard(), [told("added")]);

    w.act(ANNA);
    w.wants(&own, true, true, false);
    w.act(BEN);
    w.remove(&made);
    assert!(w.heard().is_empty());
}

#[test]
fn a_reminder_of_ones_own_is_no_news() {
    let mut w = World::new();
    let own = w.own();
    w.share(&own, "view");
    w.act(BEN);
    w.wants(&own, true, true, true);
    w.act(ANNA);
    let plain = event("plan", "20270302T090000Z", "");
    let alarm = "BEGIN:VALARM\r\nACTION:DISPLAY\r\nTRIGGER:-PT15M\r\nEND:VALARM\r\nEND:VEVENT\r\n";
    w.put("plan.ics", &plain);
    assert_eq!(w.heard().len(), 1);
    w.put("plan.ics", &plain.replace("END:VEVENT\r\n", alarm));
    assert!(w.heard().is_empty());
}

#[test]
fn an_event_moved_to_another_calendar_is_news_in_both() {
    let mut w = World::new();
    let own = w.own();
    let wanted = json!({"name": "Team", "color": "#3b7bd4"});
    let made = w.call(Method::Post, "/calendars", &wanted);
    let team = made["id"].as_str().unwrap().to_owned();
    let event = w.create(&own, fields("Choir", "2027-03-02T09:00:00"), json!([]));
    for calendar in [&own, &team] {
        w.share(calendar, "view");
        w.act(BEN);
        w.wants(calendar, true, true, true);
        w.act(ANNA);
    }
    let input = json!({
        "calendarId": own, "uid": event["uid"], "scope": "all", "recurrenceId": null,
        "patch": {}, "recurrenceRules": null, "moveTo": team, "expectedSequence": event["sequence"]
    });
    w.call(Method::Put, "/events", &input);
    let to_ben = |kind: &str, place: &str| format!("ben {kind}: Anna Berg / Choir / {place}");
    assert_eq!(
        w.heard(),
        [to_ben("removed", "Personal"), to_ben("added", "Team")]
    );
}
