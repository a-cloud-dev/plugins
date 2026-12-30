use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

use crate::kit::{Kit, holder, reason, value};

impl Kit {
    #[track_caller]
    fn problem(&mut self) -> String {
        let path = self.at("/changes");
        let ahead = self.props(&path)["ahead"].clone();
        let why = ahead[0]["problem"].as_str().unwrap_or_default().to_owned();
        assert!(!why.is_empty(), "{ahead}");
        why
    }

    fn plan(&mut self, seat: i64, day: &str, patch: Value) -> Answer {
        let path = self.at(&format!("/seats/{seat}"));
        self.put(&path, json!({"patch": patch, "day": day}))
    }

    fn day_comes(&mut self) {
        let moved = self.app.run(|| {
            acloud::db::statement(r#"UPDATE "planned" SET "day" = '2020-01-01'"#).execute()
        });
        moved.expect("the day is moved");
        self.app.run_job("planned", "").expect("the job runs");
        self.app.run_jobs().expect("the rest runs");
        self.ada();
    }
}

#[test]
fn a_change_waits_for_its_day_and_then_shows() {
    let mut kit = Kit::start();
    let top = kit.person("Mara Lindqvist", "Director", None);
    let seat = kit.person("Jonas Barkholt", "Production", None);
    let done = value(kit.plan(seat, "2199-01-01", json!({"lead": top})));
    assert!(done["planned"].is_i64());
    assert_eq!(kit.named("Jonas Barkholt").lead, None);
    assert_eq!(kit.card(seat)["waiting"][0]["day"], "2199-01-01");
    let path = kit.at("/changes");
    let ahead = kit.props(&path)["ahead"].clone();
    assert_eq!(ahead[0]["differences"][0]["after"], "Mara Lindqvist");
    kit.app.run_job("planned", "").expect("the job runs");
    assert_eq!(kit.ada().named("Jonas Barkholt").lead, None);
    kit.day_comes();
    assert_eq!(kit.named("Jonas Barkholt").lead, Some(top));
    assert_eq!(kit.card(seat)["waiting"], json!([]));
    let steps = kit.props(&path)["steps"]["steps"].clone();
    assert_eq!(
        (&steps[0]["action"], &steps[0]["by"]),
        (&json!("planned"), &json!("Ada Berg"))
    );
}

#[test]
fn a_change_without_a_day_to_wait_for_shows_at_once() {
    let mut kit = Kit::start();
    let seat = kit.person("Jonas Barkholt", "Production", None);
    kit.plan(seat, "2001-01-01", json!({"title": "Head"}));
    assert_eq!(kit.named("Jonas Barkholt").title, "Head");
    let why = reason(kit.plan(seat, "2199-02-31", json!({"title": "No"})));
    assert_eq!(why, "This is not a date");
}

#[test]
fn a_change_that_no_longer_fits_says_why_and_stays() {
    let mut kit = Kit::start();
    let top = kit.person("Mara Lindqvist", "Director", None);
    let seat = kit.person("Jonas Barkholt", "Production", None);
    kit.plan(seat, "2199-01-01", json!({"lead": top}));
    kit.changed(top, json!({"lead": seat}));
    kit.day_comes();
    assert_eq!(kit.named("Jonas Barkholt").lead, None);
    let path = kit.at("/changes");
    let ahead = kit.props(&path)["ahead"].clone();
    assert!(
        ahead[0]["problem"]
            .as_str()
            .is_some_and(|why| !why.is_empty())
    );
}

#[test]
fn a_waiting_change_is_seen_and_cancelled_only_by_who_may_change() {
    let mut kit = Kit::start();
    let seat = kit.person("Jonas Barkholt", "Production", None);
    let done = value(kit.plan(seat, "2199-01-01", json!({"title": "Head"})));
    let path = kit.at(&format!("/planned/{}", done["planned"]));
    assert_eq!(kit.ben().card(seat)["waiting"], json!([]));
    assert_eq!(kit.delete(&path, json!({})), Answer::NotFound);
    assert_eq!(kit.ada().delete(&path, json!({})), Answer::Done);
    assert_eq!(kit.card(seat)["waiting"], json!([]));
}

#[test]
fn a_change_stays_when_its_author_may_no_longer_edit() {
    let mut kit = Kit::start();
    let seat = kit.person("Jonas Barkholt", "Production", None);
    kit.let_in("user:2", Some("edit"));
    kit.ben().plan(seat, "2199-01-01", json!({"title": "Head"}));
    kit.ada().let_in("user:2", Some("view"));
    kit.day_comes();
    assert_eq!(kit.named("Jonas Barkholt").title, "Production");
    assert_eq!(kit.problem(), "You may not change this position");
}

#[test]
fn a_change_stays_when_the_account_of_its_author_is_gone() {
    let mut kit = Kit::start();
    let seat = kit.person("Jonas Barkholt", "Production", None);
    kit.let_in("user:2", Some("edit"));
    kit.ben().plan(seat, "2199-01-01", json!({"title": "Head"}));
    kit.app.stand_ins().send_away("2");
    kit.day_comes();
    assert_eq!(kit.named("Jonas Barkholt").title, "Production");
    assert!(!kit.problem().is_empty());
}

#[test]
fn a_change_of_a_lead_stays_when_the_person_left_their_part() {
    let mut kit = Kit::start();
    let top = kit.person("Mara Lindqvist", "Director", None);
    let ben = kit.account("2", "Mechanics", Some(top));
    let beside = kit.person("Selma Aydin", "Engineer", Some(ben));
    let seat = kit.person("Omar Haddad", "Engineer", Some(ben));
    kit.settle(true, true, &[]);
    kit.ben().plan(seat, "2199-01-01", json!({"lead": beside}));
    kit.ada().changed(seat, json!({"lead": top}));
    kit.day_comes();
    assert_eq!(kit.named("Omar Haddad").lead, Some(top));
    assert!(!kit.problem().is_empty());
}

#[test]
fn a_planned_change_brings_only_what_was_changed() {
    let mut kit = Kit::start();
    let seat = kit.add(
        json!({"title": "Reception", "holders": [holder("Lea Winter"), holder("Nora Engel")]}),
    );
    let mut held = kit.card(seat)["holders"].clone();
    held[0]["phone"] = json!("12 34");
    kit.plan(
        seat,
        "2199-01-01",
        json!({"title": "Reception", "holders": [held[0], held[1], holder("Emil Strand")]}),
    );
    let mut now = kit.card(seat)["holders"].clone();
    now[1]["phone"] = json!("56 78");
    now[0]["place"] = json!("Kiel");
    kit.changed(seat, json!({"title": "Front desk", "holders": now}));
    kit.day_comes();
    let card = kit.card(seat);
    assert_eq!(card["title"], "Front desk");
    let people = card["holders"].clone();
    assert_eq!(
        (&people[0]["phone"], &people[0]["place"]),
        (&json!("12 34"), &json!("Kiel"))
    );
    assert_eq!(people[1]["phone"], "56 78");
    assert_eq!(people[2]["name"], "Emil Strand");
}

#[test]
fn a_new_position_waits_for_its_day_too() {
    let mut kit = Kit::start();
    let top = kit.person("Mara Lindqvist", "Director", None);
    let path = kit.at("/seats");
    let input = json!({"patch": {"title": "Driver", "lead": top, "holders": [holder("Omar Haddad")]}, "day": "2199-01-01"});
    assert!(value(kit.post(&path, input))["planned"].is_i64());
    assert_eq!(kit.places().len(), 1);
    let path = kit.at("/changes");
    let ahead = kit.props(&path)["ahead"].clone();
    assert_eq!(
        (&ahead[0]["label"], &ahead[0]["seat"]),
        (&json!("Omar Haddad"), &json!(null))
    );
    kit.day_comes();
    assert_eq!(kit.named("Omar Haddad").lead, Some(top));
}

#[test]
fn many_changes_of_one_day_are_done_in_portions() {
    let mut kit = Kit::start();
    let seats: Vec<i64> = (0..55)
        .map(|at| kit.person(&format!("Person {at}"), "Old", None))
        .collect();
    for seat in &seats {
        kit.plan(*seat, "2199-01-01", json!({"title": "New"}));
    }
    kit.app
        .run(|| acloud::db::statement(r#"UPDATE "planned" SET "day" = '2020-01-01'"#).execute())
        .expect("the day is moved");
    kit.app.run_job("planned", "").expect("the job runs");
    let done = |kit: &mut Kit| {
        kit.ada()
            .places()
            .iter()
            .filter(|one| one.title == "New")
            .count()
    };
    assert!(done(&mut kit) < seats.len(), "one run does not do all");
    kit.app.run_jobs().expect("the rest runs");
    assert_eq!(done(&mut kit), seats.len());
}

#[test]
fn a_former_editor_sees_nothing_of_a_change_they_once_planned() {
    let mut kit = Kit::start();
    let top = kit.person("Mara Lindqvist", "Director", None);
    let ben = kit.account("2", "Mechanics", Some(top));
    kit.person("Omar Haddad", "Engineer", Some(ben));
    let seat = kit.person("Jonas Barkholt", "Production", Some(top));
    kit.settle(true, true, &["phone"]);
    kit.let_in("user:2", Some("edit"));
    let holders = |kit: &mut Kit, phone: &str| {
        let mut held = kit.card(seat)["holders"].clone();
        held[0]["phone"] = json!(phone);
        json!({"holders": held})
    };
    let patch = holders(kit.ben(), "11 11");
    let row = value(kit.plan(seat, "2199-01-01", patch))["planned"].clone();
    let path = kit.at("/seats");
    kit.post(
        &path,
        json!({"patch": {"title": "Driver", "lead": top}, "day": "2199-01-01"}),
    );
    let patch = holders(kit.ada(), "99 99");
    kit.changed(seat, patch);
    kit.let_in("user:2", Some("view"));
    let changes = kit.at("/changes");
    let shown = kit.ben().props(&changes);
    assert_eq!(shown["ahead"], json!([]), "{shown}");
    assert_eq!(kit.card(seat)["waiting"], json!([]));
    let path = kit.at(&format!("/planned/{row}"));
    assert_eq!(kit.delete(&path, json!({})), Answer::NotFound);
    assert_eq!(
        kit.ada().props(&changes)["ahead"].as_array().map(Vec::len),
        Some(2)
    );
}
