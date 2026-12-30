use acloud::db;
use acloud::events::platform::PERSON_REMOVED;
use acloud::farewell::GivenTo;
use acloud::http::Method;
use acloud::serde_json::{Value, json};

use crate::common::*;

fn planned(w: &mut World, title: &str, privacy: &str) -> Value {
    let own = w.own();
    let mut told = fields(title, "2027-03-02T09:00:00");
    told["privacy"] = json!(privacy);
    w.create(&own, told, json!([]))
}

fn titles(w: &mut World, who: (&str, &str)) -> Vec<String> {
    w.act(who);
    let events = w.events(1_803_800_000, 1_804_200_000);
    let title = |event: &Value| event["title"].as_str().unwrap_or_default().to_owned();
    let mut found: Vec<String> = events.iter().map(title).collect();
    found.sort();
    found
}

fn finds(w: &mut World, who: (&str, &str), title: &str) -> bool {
    let found = w.entries().into_iter().find(|one| one.title == title);
    found.is_some_and(|one| w.app.stand_ins().finds(who.0, &one.id))
}

#[test]
fn a_hand_over_that_failed_half_way_is_finished_by_the_next_try() {
    let mut w = World::new();
    w.act(BEN);
    w.own();
    w.act(ANNA);
    planned(&mut w, "Harbour review", "public");
    w.sql(r#"INSERT INTO "export" ("person", "at", "state") VALUES ('anna', 0, '{}')"#);
    w.app
        .stand_ins()
        .remove_person(ANNA.0, GivenTo::Person(BEN.0.to_owned()));
    assert!(w.app.deliver(PERSON_REMOVED, ANNA.0).is_err());
    w.sql(r#"DELETE FROM "export""#);

    w.app.deliver(PERSON_REMOVED, ANNA.0).unwrap();

    assert_eq!(titles(&mut w, BEN), ["Harbour review"]);
    assert_eq!(rows(&mut w), 0);
}

#[test]
fn who_is_chosen_gets_private_events_too_and_is_told_so() {
    let mut w = World::new();
    w.act(BEN);
    w.own();
    w.act(ANNA);
    planned(&mut w, "Doctor", "private");

    w.gone(ANNA.0, GivenTo::Person(BEN.0.to_owned()));

    assert_eq!(titles(&mut w, BEN), ["Doctor"]);
    let told = w.app.stand_ins().notifications.clone();
    let text = format!("{told:?}");
    assert!(text.contains("received"), "{text}");
}

fn kept_for(w: &mut World, others: &[(&str, &str)]) -> String {
    let shared = w.own();
    planned(w, "Harbour review", "public");
    planned(w, "Doctor", "private");
    for who in others {
        w.share_with(who.0, &shared, "edit");
    }
    shared
}

fn rows(w: &mut World) -> i64 {
    let count = r#"SELECT count(*) FROM "calendar" WHERE "owner" = 'anna'"#;
    let found = w.app.run(|| db::statement(count).one::<(i64,)>());
    found.unwrap().map_or(0, |(count,)| count)
}

#[test]
fn private_events_of_a_gone_person_stay_hidden_from_those_who_keep_the_calendar() {
    let mut w = World::new();
    kept_for(&mut w, &[BEN]);
    w.entries();

    w.gone(ANNA.0, GivenTo::Nobody);

    assert_eq!(titles(&mut w, BEN), ["Harbour review"]);
    assert!(finds(&mut w, BEN, "Harbour review"));
    assert!(!finds(&mut w, BEN, "Doctor"));
}

#[test]
fn the_calendar_of_a_gone_person_goes_with_its_last_share() {
    let mut w = World::new();
    let shared = kept_for(&mut w, &[BEN, MIA]);
    w.gone(ANNA.0, GivenTo::Nobody);
    w.act(BEN);
    w.call(
        Method::Post,
        &format!("/calendars/{shared}/leave"),
        &json!({}),
    );
    assert_eq!(rows(&mut w), 1);

    w.act(MIA);
    w.call(
        Method::Post,
        &format!("/calendars/{shared}/leave"),
        &json!({}),
    );

    while w.app.run_jobs().unwrap() > 0 {}
    assert_eq!(rows(&mut w), 0);
}

#[test]
fn the_calendar_of_a_gone_person_goes_with_the_last_of_those_who_had_it() {
    let mut w = World::new();
    kept_for(&mut w, &[BEN]);
    w.gone(ANNA.0, GivenTo::Nobody);
    assert_eq!(rows(&mut w), 1);

    w.gone(BEN.0, GivenTo::Nobody);

    while w.app.run_jobs().unwrap() > 0 {}
    assert_eq!(rows(&mut w), 0);
}

#[test]
fn guests_of_a_gone_organizer_hear_nothing_of_a_cancellation() {
    let mut w = World::new();
    w.act(BEN);
    let bens = w.own();
    w.act(ANNA);
    let meeting = with_guests(
        &mut w,
        "Planning",
        &["mia@example.org", "cara@outside.example"],
    );
    w.app.stand_ins().confirm_address(MIA.0, "mia@example.org");
    let own = w.own();
    w.create(&own, meeting, json!([]));
    w.sent();
    w.gone(ANNA.0, GivenTo::Person(BEN.0.to_owned()));
    w.act(BEN);
    let events = w.events(1_803_800_000, 1_804_200_000);
    let found = events
        .iter()
        .find(|one| one["title"] == "Planning")
        .unwrap();
    w.app.stand_ins().notifications.clear();
    let gone = json!({"calendarId": found["calendarId"], "uid": found["uid"], "scope": "all", "recurrenceId": null, "expectedSequence": found["sequence"]});

    w.call(Method::Post, "/events/delete", &gone);

    assert_ne!(found["calendarId"], bens.as_str());
    assert!(w.told_nobody(), "{:?}", w.app.stand_ins().notifications);
    assert!(w.sent().is_empty());
}

#[test]
fn a_share_somebody_left_no_longer_shows_titles_in_their_search() {
    let mut w = World::new();
    let shared = kept_for(&mut w, &[BEN]);
    w.entries();
    assert!(finds(&mut w, BEN, "Harbour review"));
    w.app.stand_ins().add_group("team", "Team", &[BEN.0]);
    w.act(BEN);
    w.call(
        Method::Post,
        &format!("/calendars/{shared}/leave"),
        &json!({}),
    );

    w.act(ANNA);
    let wanted = json!({"id": "team", "kind": "group", "role": "busy"});
    w.call(Method::Put, &format!("/calendars/{shared}/shares"), &wanted);
    w.entries();

    assert!(!finds(&mut w, BEN, "Harbour review"));
}

fn handed_by_the_administrators(w: &mut World, calendar: &str, to: (&str, &str)) {
    let all = ["busy", "view", "edit", "share"];
    let calendar = calendar.to_owned();
    w.app
        .run(|| {
            acloud::sharing::Resource::new("calendar", "calendar", calendar)
                .share(&acloud::sharing::Grantee::User(to.0.to_owned()), &all)
        })
        .unwrap();
}

#[test]
fn a_kept_calendar_somebody_was_given_since_is_never_deleted() {
    let mut w = World::new();
    let shared = w.own();
    planned(&mut w, "Harbour review", "public");
    planned(&mut w, "Doctor", "private");
    w.share_with(BEN.0, &shared, "manage");
    w.gone(ANNA.0, GivenTo::Nobody);
    w.act(BEN);
    handed_by_the_administrators(&mut w, &shared, MIA);

    w.call(
        Method::Post,
        &format!("/calendars/{shared}/leave"),
        &json!({}),
    );
    while w.app.run_jobs().unwrap() > 0 {}

    assert_eq!(titles(&mut w, MIA), ["Doctor", "Harbour review"]);
    w.page("/");
    assert!(finds(&mut w, MIA, "Doctor"));
}

#[test]
fn no_reminder_of_a_hidden_event_of_a_gone_person_reaches_anybody() {
    let mut w = World::new();
    let shared = w.own();
    w.share_with(BEN.0, &shared, "edit");
    w.alarmed("doctor", 240, "CLASS:PRIVATE\r\n");
    w.gone(ANNA.0, GivenTo::Nobody);
    w.last_looked(120);

    let rung = w.rung();

    assert!(rung.is_empty(), "{rung:?}");
}
