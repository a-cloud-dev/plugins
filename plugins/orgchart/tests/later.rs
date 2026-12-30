use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

use crate::kit::{Kit, reason, value};

impl Kit {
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
    assert!(matches!(kit.delete(&path, json!({})), Answer::Invalid(_)));
    assert_eq!(kit.ada().delete(&path, json!({})), Answer::Done);
    assert_eq!(kit.card(seat)["waiting"], json!([]));
}
