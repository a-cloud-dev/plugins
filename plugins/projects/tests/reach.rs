use acloud::serde_json::{Value, json};

use crate::common::{ANNA, BEN, World};

fn act(kind: &str, argument: &str) -> Value {
    json!({"kind": kind, "argument": argument})
}

fn rule(name: &str, event: &str, action: Value, projects: &[i64]) -> Value {
    json!({"name": name, "event": event, "steps": [{"actions": [action]}], "projects": projects})
}

#[test]
fn a_rule_reaches_further_projects_and_can_be_left_there() {
    let mut w = World::new();
    w.project("ONE");
    let two = w.project("TWO");
    w.project("SIX");
    let done = w.named("ONE", "statuses", "Done");
    w.send(
        "/ONE/rules",
        rule("Sort", "created", act("label", "sorted"), &[two]),
    );
    let mut closed = rule("Closed", "moved", act("label", "closed"), &[two]);
    closed["toStatusId"] = json!(done);
    w.send("/ONE/rules", closed);
    w.issue("ONE", "Here");
    let there = w.issue("TWO", "There");
    w.issue("SIX", "Untouched");
    w.app.run_jobs().unwrap();
    assert_eq!(w.found("labels = sorted ORDER BY key"), ["ONE-1", "TWO-1"]);

    let started = w.named("TWO", "statuses", "In Progress");
    w.send(
        &format!("/issue/{there}/move"),
        json!({"statusId": started}),
    );
    w.app.run_jobs().unwrap();
    assert!(w.found("labels = closed").is_empty());
    let done = w.named("TWO", "statuses", "Done");
    w.send(&format!("/issue/{there}/move"), json!({"statusId": done}));
    w.app.run_jobs().unwrap();
    assert_eq!(w.found("labels = closed"), ["TWO-1"]);

    let seen = w.read("/TWO/rules");
    assert_eq!(
        (&seen[0]["home"], &seen[0]["projects"]),
        (&json!("ONE"), &json!([]))
    );
    assert_eq!(w.read("/ONE/rules")[0]["projects"], json!([two]));
    assert_eq!(w.read("/TWO/rules/runs")[0]["key"], "TWO-1");
    let left = format!("/rules/{}/projects/TWO", seen[0]["id"]);
    assert_eq!(w.app.delete(&left).status, 204);
    assert_eq!(w.app.delete(&left).status, 404);
    w.issue("TWO", "Later");
    w.app.run_jobs().unwrap();
    assert_eq!(w.found("labels = sorted ORDER BY key"), ["ONE-1", "TWO-1"]);
}

#[test]
fn a_move_goes_by_the_name_of_the_status_and_links_cross_projects() {
    let mut w = World::new();
    w.project("ONE");
    let two = w.project("TWO");
    let done = w.named("ONE", "statuses", "Done");
    let mut rule = rule("Together", "moved", act("move", &done.to_string()), &[two]);
    rule["toStatusId"] = json!(done);
    rule["steps"][0]["scope"] = json!("linked");
    rule["steps"][0]["query"] = json!("statusCategory != Done");
    w.send("/ONE/rules", rule);
    let one = w.issue("ONE", "Order the rope");
    w.issue("TWO", "Moor the ship");
    w.send(
        &format!("/issue/{one}/links"),
        json!({"kind": "relates", "issue": "TWO-1"}),
    );
    w.send(&format!("/issue/{one}/move"), json!({"statusId": done}));
    w.app.run_jobs().unwrap();
    assert_eq!(w.found("status = Done ORDER BY key"), ["ONE-1", "TWO-1"]);
}

#[test]
fn a_rule_reaches_only_where_its_author_administers() {
    let mut w = World::new();
    let one = w.project("ONE");
    let two = w.project("TWO");
    w.member("ONE", BEN, "admin");
    w.member("TWO", BEN, "member");
    let made = w.send(
        "/ONE/rules",
        rule("Sort", "created", act("label", "sorted"), &[one, two]),
    );
    assert_eq!(made["projects"], json!([two]));
    let path = format!("/rules/{}", made["id"]);

    w.act(BEN);
    let mine = rule("Mine", "created", act("label", "mine"), &[two]);
    assert_eq!(w.app.post("/ONE/rules", &mine).status, 403);
    assert_eq!(w.app.put(&path, &mine).status, 403);
    assert_eq!(w.app.delete(&format!("{path}/projects/TWO")).status, 403);
    let mut off = mine.clone();
    off["enabled"] = json!(false);
    assert_eq!(w.put(&path, off)["projects"], json!([two]));
    assert_eq!(w.app.put(&path, &mine).status, 403);

    w.act(ANNA);
    w.put(&path, mine);
    w.member("TWO", BEN, "admin");
    w.act(BEN);
    w.put(&path, rule("Mine", "created", act("label", "mine"), &[two]));
    w.act(ANNA);
    w.member("TWO", BEN, "member");
    w.issue("TWO", "No longer his");
    w.issue("ONE", "Still his");
    w.app.run_jobs().unwrap();
    assert_eq!(w.found("labels = mine"), ["ONE-1"]);
}
