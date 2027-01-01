use crate::common::*;
use acloud::serde_json::{Value, json};

const EVERY_DAY: [i32; 7] = [0, 1, 2, 3, 4, 5, 6];

fn filter(w: &mut World, query: &str) -> i64 {
    let made = json!({"name": "Lamps", "query": query});
    w.send("/filters", made)["id"].as_i64().unwrap()
}

fn subscribe(w: &mut World, id: i64, days: &[i32]) -> Value {
    w.put(
        &format!("/filters/{id}/subscription"),
        json!({"days": days}),
    )
}

fn morning(w: &mut World) -> Vec<(String, String)> {
    let before = w.app.stand_ins().notifications.len();
    w.app.run_job("send_filters", "null").unwrap();
    w.app.run_jobs().unwrap();
    let held = w.app.stand_ins();
    let sent = held.notifications[before..].iter();
    sent.map(|(to, notice)| (to.join(","), format!("{notice:?}")))
        .collect()
}

fn next_day(w: &mut World) {
    w.app
        .run(|| {
            acloud::db::statement(r#"UPDATE "filter_subscription" SET "sent_on" = '2020-01-01'"#)
                .execute()
        })
        .unwrap();
}

#[test]
fn a_filter_tells_in_the_morning_how_much_it_finds_and_what_is_new() {
    let mut w = World::new();
    w.wake(ANNA);
    w.project("SUB");
    let id = filter(&mut w, "project = SUB AND labels = lamp");
    assert_eq!(subscribe(&mut w, id, &EVERY_DAY)["days"], json!(EVERY_DAY));
    assert_eq!(morning(&mut w), [], "nothing found, nothing said");
    next_day(&mut w);
    for name in ["Quay", "Pier"] {
        let issue = w.issue("SUB", name);
        let label = json!({"labels": ["lamp"]});
        let answer = w.app.patch(&format!("/issue/{issue}"), &label);
        w.ok(answer);
    }
    let told = morning(&mut w);
    assert_eq!((told.len(), told[0].0.as_str()), (1, "anna"));
    assert!(told[0].1.contains("filter_new"), "{told:?}");
    assert_eq!(morning(&mut w), [], "once a day");
    next_day(&mut w);
    let told = morning(&mut w);
    assert!(!told[0].1.contains("filter_new"), "{told:?}");
    assert_eq!(subscribe(&mut w, id, &[])["days"], json!([]));
    next_day(&mut w);
    assert_eq!(morning(&mut w), []);
    let wrong = json!({"days": [7]});
    let address = format!("/filters/{id}/subscription");
    assert_eq!(w.app.put(&address, &wrong).status, 422);
}

#[test]
fn a_subscription_counts_what_its_person_may_see_and_ends_with_the_share() {
    let mut w = World::new();
    w.wake(BEN);
    for key in ["OPEN", "SHUT"] {
        w.project(key);
        w.issue(key, "Lamp");
    }
    w.member("OPEN", BEN, "viewer");
    let id = filter(&mut w, "summary ~ Lamp");
    let address = format!("/filters/{id}/subscription");
    w.act(BEN);
    let days = json!({"days": EVERY_DAY});
    assert_eq!(w.app.put(&address, &days).status, 404);
    w.act(ANNA);
    let shares = w.send(&format!("/filters/{id}/shares"), json!({"userId": BEN.0}));
    w.act(BEN);
    subscribe(&mut w, id, &EVERY_DAY);
    let told = morning(&mut w);
    assert_eq!((told.len(), told[0].0.as_str()), (1, "ben"));
    assert!(told[0].1.contains("\"1\""), "{told:?}");
    w.act(ANNA);
    let share = shares[0]["id"].as_i64().unwrap();
    let gone = w.app.delete(&format!("/filters/{id}/shares/{share}"));
    w.ok(gone);
    next_day(&mut w);
    assert_eq!(morning(&mut w), []);
    let left = r#"SELECT count(*) FROM "filter_subscription""#;
    let left: Vec<(i64,)> = w.app.run(|| acloud::db::statement(left).rows()).unwrap();
    assert_eq!(left, [(0,)]);
}

#[test]
fn a_subscription_waits_while_its_person_is_switched_off() {
    let mut w = World::new();
    w.wake(BEN);
    w.project("OPEN");
    w.issue("OPEN", "Lamp");
    w.member("OPEN", BEN, "viewer");
    let id = filter(&mut w, "summary ~ Lamp");
    let shares = w.send(&format!("/filters/{id}/shares"), json!({"userId": BEN.0}));
    w.act(BEN);
    subscribe(&mut w, id, &EVERY_DAY);
    w.act(ANNA);
    let share = shares[0]["id"].as_i64().unwrap();
    let gone = w.app.delete(&format!("/filters/{id}/shares/{share}"));
    w.ok(gone);
    w.app.stand_ins().send_away(BEN.0);
    assert_eq!(morning(&mut w), []);
    let left = r#"SELECT count(*) FROM "filter_subscription""#;
    let left: Vec<(i64,)> = w.app.run(|| acloud::db::statement(left).rows()).unwrap();
    assert_eq!(left, [(1,)]);
}
