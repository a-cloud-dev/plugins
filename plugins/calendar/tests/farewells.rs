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
fn a_calendar_that_was_let_go_leaves_no_rows_when_the_rest_failed() {
    let mut w = World::new();
    planned(&mut w, "Harbour review", "public");
    w.sql(r#"INSERT INTO "export" ("person", "at", "state") VALUES ('anna', 0, '{}')"#);
    w.app.stand_ins().remove_person(ANNA.0, GivenTo::Nobody);
    assert!(w.app.deliver(PERSON_REMOVED, ANNA.0).is_err());
    w.sql(r#"DELETE FROM "export""#);

    w.app.deliver(PERSON_REMOVED, ANNA.0).unwrap();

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
fn the_calendar_of_a_gone_person_is_kept_when_its_last_share_ends() {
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
    assert_eq!(rows(&mut w), 1);
}

#[test]
fn the_calendar_of_a_gone_person_is_kept_when_those_who_had_it_are_gone() {
    let mut w = World::new();
    kept_for(&mut w, &[BEN]);
    w.gone(ANNA.0, GivenTo::Nobody);
    assert_eq!(rows(&mut w), 1);

    w.gone(BEN.0, GivenTo::Nobody);

    while w.app.run_jobs().unwrap() > 0 {}
    assert_eq!(rows(&mut w), 1);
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

const DORA: (&str, &str) = ("dora", "Dora");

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

fn drops_out_unheard(w: &mut World, calendar: &str) {
    w.act(DORA);
    let calendar = calendar.to_owned();
    w.app
        .run(|| {
            let resource = acloud::sharing::Resource::new("calendar", "calendar", calendar);
            let mine = acloud::sharing::Grantee::User(DORA.0.to_owned());
            let held = resource.shares()?;
            held.iter()
                .filter(|share| share.grantee == mine)
                .try_for_each(|share| acloud::sharing::revoke(share.id))
        })
        .unwrap();
}

fn kept_with_dora_and_ben(w: &mut World, bens_role: &str) -> String {
    let shared = w.own();
    w.app.stand_ins().add_person(DORA.0, DORA.1);
    planned(w, "Harbour review", "public");
    planned(w, "Doctor", "private");
    w.share_with(DORA.0, &shared, "manage");
    w.share_with(BEN.0, &shared, bens_role);
    w.gone(ANNA.0, GivenTo::Nobody);
    shared
}

fn leaves(w: &mut World, who: (&str, &str), calendar: &str) {
    w.act(who);
    w.call(
        Method::Post,
        &format!("/calendars/{calendar}/leave"),
        &json!({}),
    );
    while w.app.run_jobs().unwrap() > 0 {}
}

fn mia_looks(w: &mut World) {
    w.act(MIA);
    w.page("/");
    while w.app.run_jobs().unwrap() > 0 {}
}

fn doctor_is_hidden_from(w: &mut World, who: (&str, &str)) -> bool {
    !titles(w, who).contains(&"Doctor".to_owned())
}

fn assert_all_events_are_with_mia(w: &mut World) {
    assert_eq!(titles(w, MIA), ["Doctor", "Harbour review"]);
}

#[test]
fn a_kept_calendar_somebody_was_given_since_is_theirs_and_settling_twice_changes_nothing() {
    let mut w = World::new();
    let shared = kept_with_dora_and_ben(&mut w, "edit");
    w.act(DORA);
    handed_by_the_administrators(&mut w, &shared, MIA);

    leaves(&mut w, DORA, &shared);
    let input = format!("\"{shared}\"");
    w.app.run_job("settle", &input).unwrap();
    w.app.run_job("settle", &input).unwrap();

    assert_all_events_are_with_mia(&mut w);
}

#[test]
fn a_kept_calendar_stays_while_who_it_was_given_to_is_away() {
    let mut w = World::new();
    let shared = kept_with_dora_and_ben(&mut w, "edit");
    w.act(DORA);
    handed_by_the_administrators(&mut w, &shared, MIA);
    w.app.stand_ins().send_away(MIA.0);
    drops_out_unheard(&mut w, &shared);

    leaves(&mut w, BEN, &shared);

    assert_all_events_are_with_mia(&mut w);
}

#[test]
fn a_kept_calendar_nobody_held_for_a_while_is_whole_for_who_is_given_it() {
    let mut w = World::new();
    let shared = kept_with_dora_and_ben(&mut w, "edit");
    leaves(&mut w, BEN, &shared);
    w.act(DORA);
    handed_by_the_administrators(&mut w, &shared, MIA);
    drops_out_unheard(&mut w, &shared);

    mia_looks(&mut w);

    assert_all_events_are_with_mia(&mut w);
}

#[test]
fn private_events_stay_hidden_while_an_old_manager_and_somebody_new_both_hold_it() {
    let mut w = World::new();
    let shared = kept_with_dora_and_ben(&mut w, "edit");
    w.act(DORA);
    handed_by_the_administrators(&mut w, &shared, MIA);

    mia_looks(&mut w);
    assert!(doctor_is_hidden_from(&mut w, MIA));
    assert!(doctor_is_hidden_from(&mut w, DORA));
    leaves(&mut w, DORA, &shared);

    assert_all_events_are_with_mia(&mut w);
}

#[test]
fn a_calendar_that_changed_hands_is_found_by_those_who_kept_it() {
    let mut w = World::new();
    let shared = kept_with_dora_and_ben(&mut w, "edit");
    w.entries();
    w.act(DORA);
    handed_by_the_administrators(&mut w, &shared, MIA);

    leaves(&mut w, DORA, &shared);

    assert!(finds(&mut w, BEN, "Harbour review"));
    assert!(!finds(&mut w, BEN, "Doctor"));
}

#[test]
fn a_manager_the_owner_had_appointed_does_not_become_the_owner() {
    let mut w = World::new();
    kept_with_dora_and_ben(&mut w, "edit");

    w.act(DORA);
    w.page("/");
    while w.app.run_jobs().unwrap() > 0 {}

    assert!(doctor_is_hidden_from(&mut w, DORA));
    assert_eq!(rows(&mut w), 1);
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

fn told_of(w: &mut World, word: &str) -> i64 {
    let count = r#"SELECT count(*) FROM "orphan" WHERE "grantee" = $1"#;
    let word = word.to_owned();
    let found = w
        .app
        .run(move || db::statement(count).bind(word).one::<(i64,)>());
    found.unwrap().map_or(0, |(count,)| count)
}

#[test]
fn whoever_is_gone_is_no_holder_and_the_calendar_is_still_looked_at() {
    let mut w = World::new();
    let shared = kept_for(&mut w, &[]);
    w.share_with(BEN.0, &shared, "manage");
    w.share_with(MIA.0, &shared, "manage");
    w.gone(ANNA.0, GivenTo::Nobody);
    while w.app.run_jobs().unwrap() > 0 {}
    w.sql(r#"DELETE FROM "orphan" WHERE "grantee" = 'u:mia'"#);

    w.gone(MIA.0, GivenTo::Nobody);

    assert_eq!(told_of(&mut w, "u:mia") + told_of(&mut w, "m:mia"), 0);
    assert!(told_of(&mut w, "m:ben") > 0);
    assert!(w.app.run_jobs().unwrap() > 0);
}
