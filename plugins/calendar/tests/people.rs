#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use acloud::collections::Key;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};
use common::*;

const MARCH: i64 = 1_803_859_200;
const APRIL: i64 = 1_806_537_600;

fn share(w: &mut World, calendar: &str, role: &str) -> Value {
    let wanted = json!({"id": BEN.0, "kind": "user", "role": role});
    w.call(
        Method::Put,
        &format!("/calendars/{calendar}/shares"),
        &wanted,
    )
}

fn rename(w: &mut World, event: &Value) -> Answer {
    let input = json!({
        "calendarId": event["calendarId"], "uid": event["uid"], "scope": "all",
        "recurrenceId": null, "patch": {"title": "Taken over"}, "recurrenceRules": null,
        "moveTo": null, "expectedSequence": event["sequence"]
    });
    w.visit(Method::Put, "/events", &input)
}

#[test]
fn nobody_reaches_the_calendar_of_somebody_else() {
    let mut w = World::new();
    let own = w.own();
    let made = w.create(&own, fields("Secret", "2027-03-02T09:00:00"), json!([]));
    w.act(BEN);

    assert!(w.events(MARCH, APRIL).is_empty());
    assert!(!matches!(rename(&mut w, &made), Answer::Data(_)));
    let one = format!("/calendars/{own}");
    for (method, address) in [
        (Method::Delete, one.clone()),
        (Method::Get, format!("{one}/shares")),
        (Method::Get, format!("{one}/export")),
    ] {
        let answer = w.visit(method, &address, &json!({}));
        let refused = matches!(
            answer,
            Answer::NotFound | Answer::Denied | Answer::Invalid(_)
        );
        assert!(refused, "{address}: {answer:?}");
    }
    w.act(ANNA);
    assert_eq!(w.events(MARCH, APRIL)[0]["title"], "Secret");
}

#[test]
fn a_shared_calendar_is_changed_only_with_the_right_and_only_while_shared() {
    let mut w = World::new();
    let own = w.own();
    let made = w.create(&own, fields("Plan", "2027-03-02T09:00:00"), json!([]));
    share(&mut w, &own, "view");
    w.act(BEN);
    assert_eq!(w.events(MARCH, APRIL)[0]["title"], "Plan");
    assert!(!matches!(rename(&mut w, &made), Answer::Data(_)));

    w.act(ANNA);
    let shares = share(&mut w, &own, "edit");
    w.act(BEN);
    assert!(matches!(rename(&mut w, &made), Answer::Data(_)));

    w.act(ANNA);
    let id = shares[0]["id"].as_str().unwrap();
    w.call(
        Method::Delete,
        &format!("/calendars/{own}/shares/{id}"),
        &json!({}),
    );
    w.act(BEN);
    assert!(w.events(MARCH, APRIL).is_empty());
}

#[test]
fn whoever_sees_only_free_and_busy_learns_no_titles() {
    let mut w = World::new();
    let own = w.own();
    w.create(&own, fields("Surprise", "2027-03-02T09:00:00"), json!([]));
    share(&mut w, &own, "busy");
    w.act(BEN);

    let seen = Value::from(w.events(MARCH, APRIL)).to_string();
    let found = w.read("/search?q=Surprise");
    let exported = w.visit(Method::Get, &format!("/calendars/{own}/export"), &json!({}));

    assert!(!seen.contains("Surprise"), "{seen}");
    assert!(!found.to_string().contains("Surprise"), "{found}");
    assert!(!matches!(exported, Answer::Data(_)), "{exported:?}");
}

#[test]
fn the_undo_of_somebody_else_is_not_found() {
    let mut w = World::new();
    let own = w.own();
    let made = w.create(&own, fields("Plan", "2027-03-02T09:00:00"), json!([]));
    let moved = w.change(&made, "all", None, json!({"title": "Moved"}));
    w.act(BEN);
    assert!(matches!(w.undo(&moved), Answer::NotFound));
}

#[test]
fn a_guest_is_found_invited_and_answers() {
    let mut w = World::new();
    let own = w.own();
    let me = w.page("/")["me"].clone();
    let ben = w.read("/people?q=ben")[0].clone();
    assert_eq!(ben["id"], BEN.0);
    let person = |name: &Value, email: &Value, role: &str, answer: &str| json!({"name": name, "email": email, "roles": [role], "participationStatus": answer, "kind": "individual"});
    let mut meeting = fields("Planning", "2027-03-02T09:00:00");
    meeting["participants"] = json!({
        "me": person(&me["name"], &me["addresses"][0], "owner", "accepted"),
        "ben": person(&ben["name"], &ben["address"], "attendee", "needs-action"),
    });
    let made = w.create(&own, meeting, json!([]));
    let emails: Vec<&Value> = made["participants"]
        .as_object()
        .unwrap()
        .values()
        .map(|one| &one["email"])
        .collect();
    assert!(emails.contains(&&ben["address"]), "{emails:?}");

    share(&mut w, &own, "edit");
    let key = Key::new(&own, made["uid"].as_str().unwrap());
    w.app.stand_ins().calendars.invite(BEN.0, &key, ANNA.1);
    w.act(BEN);
    let reply = json!({"calendarId": own, "uid": made["uid"], "status": "accepted"});
    assert_eq!(
        w.call(Method::Post, "/events/answer", &reply)["status"],
        "done"
    );
}

#[test]
fn hidden_calendars_and_settings_belong_to_one_person() {
    let mut w = World::new();
    let own = w.own();
    w.call(
        Method::Put,
        &format!("/calendars/{own}/shown"),
        &json!({"shown": false}),
    );
    let settings = w.page("/")["settings"].clone();
    let mut wanted = settings.clone();
    wanted["weekStart"] = json!(7);
    w.call(Method::Put, "/settings", &wanted);

    let mine = w.page("/");
    assert_eq!(mine["calendars"][0]["isVisible"], false);
    assert_eq!(mine["settings"]["weekStart"], 7);
    w.act(BEN);
    let theirs = w.page("/");
    assert_eq!(theirs["calendars"][0]["isVisible"], true);
    assert_eq!(theirs["settings"], settings);
}

#[test]
fn a_shared_calendar_has_a_colour_of_its_own_that_never_reaches_the_owner() {
    let mut w = World::new();
    let own = w.own();
    share(&mut w, &own, "manage");
    let before = w.read("/calendars")[0].clone();
    w.act(BEN);

    let all = w.read("/calendars");
    let shown = all.as_array().unwrap();
    let theirs = shown.iter().find(|one| one["id"] == own).unwrap();
    let mine = shown.iter().find(|one| one["id"] != own).unwrap();
    assert_ne!(theirs["color"], mine["color"]);
    let same = json!({"name": theirs["name"], "color": theirs["color"]});
    w.call(Method::Put, &format!("/calendars/{own}"), &same);

    w.act(ANNA);
    let after = w.read("/calendars")[0].clone();
    assert_eq!(
        (&after["name"], &after["color"]),
        (&before["name"], &before["color"])
    );
}
