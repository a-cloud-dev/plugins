#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use acloud::serde_json::{Value, json};
use common::*;

fn act(kind: &str, argument: &str) -> Value {
    json!({"kind": kind, "argument": argument})
}

fn labels(w: &mut World, id: i64) -> Value {
    w.read(&format!("/issue/{id}"))["issue"]["labels"].clone()
}

fn patch(w: &mut World, id: i64, change: Value) {
    let answer = w.app.patch(&format!("/issue/{id}"), &change);
    w.ok(answer);
}

#[test]
fn a_rule_has_a_condition_an_otherwise_and_a_log() {
    let mut w = World::new();
    w.project("AUT");
    let rule = json!({"name": "Sort", "event": "edited", "field": "priority", "query": "type = Task",
    "steps": [
        {"query": "priority = Highest", "actions": [act("label", "urgent"), act("comment", "{key} is urgent: {summary}")]},
        {"otherwise": true, "actions": [act("unlabel", "urgent")]}
    ]});
    let rule = w.send("/AUT/rules", rule);
    let id = w.issue("AUT", "Broken rope");
    patch(&mut w, id, json!({"summary": "Torn rope"}));
    w.app.run_jobs().unwrap();
    assert_eq!(w.read("/AUT/rules/runs"), json!([]));
    patch(&mut w, id, json!({"priority": 5}));
    w.app.run_jobs().unwrap();
    assert_eq!(labels(&mut w, id), json!(["urgent"]));
    let detail = w.read(&format!("/issue/{id}"));
    assert_eq!(
        detail["comments"][0]["bodyText"],
        "AUT-1 is urgent: Torn rope"
    );
    patch(&mut w, id, json!({"priority": 2}));
    w.app.run_jobs().unwrap();
    assert_eq!(labels(&mut w, id), json!([]));
    let runs = w.read("/AUT/rules/runs");
    let found: Vec<(&Value, &Value)> = runs
        .as_array()
        .unwrap()
        .iter()
        .map(|r| (&r["outcome"], &r["detail"]))
        .collect();
    assert_eq!(
        found,
        [
            (&json!("done"), &json!("unlabel")),
            (&json!("done"), &json!("label,comment"))
        ]
    );

    let mut off = rule.clone();
    off["enabled"] = json!(false);
    w.put(&format!("/rules/{}", rule["id"]), off);
    patch(&mut w, id, json!({"priority": 5}));
    w.app.run_jobs().unwrap();
    assert_eq!(labels(&mut w, id), json!([]));
    w.act(BEN);
    assert_eq!(w.get("/AUT/rules/runs").status, 404);
}

#[test]
fn a_branch_reaches_the_parent_and_the_subtasks() {
    let mut w = World::new();
    w.project("AUT");
    let done = w.named("AUT", "statuses", "Done");
    let started = w.named("AUT", "statuses", "In Progress");
    let subtask = w.named("AUT", "types", "Subtask");
    w.send("/AUT/rules", json!({"name": "Start above", "event": "moved", "toStatusId": started,
        "steps": [{"scope": "parent", "query": "status = \"To Do\"", "actions": [act("move", &started.to_string())]}]}));
    w.send("/AUT/rules", json!({"name": "Close below", "event": "moved", "toStatusId": done,
        "steps": [{"scope": "children", "query": "statusCategory != Done", "actions": [act("move", &done.to_string())]}]}));
    w.send("/AUT/rules", json!({"name": "Check list", "event": "created", "query": "type = Task",
        "steps": [{"actions": [act("subtask", "Check {summary}"), act("flag", ""), act("due", "3")]}]}));
    let id = w.issue("AUT", "Moor the ship");
    w.app.run_jobs().unwrap();
    let child = w.read("/AUT/issues/AUT-2")["issue"].clone();
    assert_eq!(
        (&child["summary"], &child["typeId"], &child["parentId"]),
        (&json!("Check Moor the ship"), &json!(subtask), &json!(id))
    );
    assert_eq!(
        w.found("flagged is not empty AND due is not empty"),
        ["AUT-1"]
    );
    w.send(
        &format!("/issue/{}/move", child["id"]),
        json!({"statusId": started}),
    );
    w.app.run_jobs().unwrap();
    assert_eq!(
        w.found("status = \"In Progress\" ORDER BY key"),
        ["AUT-1", "AUT-2"]
    );
    w.send(&format!("/issue/{id}/move"), json!({"statusId": done}));
    w.app.run_jobs().unwrap();
    assert_eq!(w.found("status = Done ORDER BY key"), ["AUT-1", "AUT-2"]);
}

#[test]
fn a_failing_rule_is_logged_and_a_condition_sees_only_its_project() {
    let mut w = World::new();
    w.project("AUT");
    w.project("OTH");
    w.issue("OTH", "Elsewhere");
    let rule = |query: &str, step: Value| json!({"name": "R", "event": "commented", "query": query, "steps": [step]});
    let into = json!({"actions": [act("sprint", "")]});
    for query in ["status = = Done", "key = OTH-1 ORDER BY key", "a) OR (b"] {
        assert_eq!(
            w.app.post("/AUT/rules", &rule(query, into.clone())).status,
            422,
            "{query}"
        );
    }
    let outside = json!({"actions": [act("assign", "ben")]});
    assert_eq!(w.app.post("/AUT/rules", &rule("", outside)).status, 422);
    let first = json!({"otherwise": true, "actions": [act("flag", "")]});
    assert_eq!(w.app.post("/AUT/rules", &rule("", first)).status, 422);
    let never = json!({"name": "N", "event": "created", "steps": [into.clone(), {"otherwise": true, "actions": [act("flag", "")]}]});
    assert_eq!(w.app.post("/AUT/rules", &never).status, 422);
    w.send("/AUT/rules", rule("", into));
    let id = w.issue("AUT", "No sprint here");
    let body = json!({"type": "doc", "content": [{"type": "paragraph", "content": [{"type": "text", "text": "hello"}]}]});
    w.send(&format!("/issue/{id}/comments"), json!({"body": body}));
    w.app.run_jobs().unwrap();
    assert_eq!(w.read("/AUT/rules/runs")[0]["outcome"], "failed");
}
