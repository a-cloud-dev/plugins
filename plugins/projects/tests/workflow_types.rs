#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use acloud::serde_json::{Value, json};
use common::*;

fn change(w: &mut World, body: Value) -> u16 {
    w.app.post("/WEB/config", &body).status
}

struct Setup {
    bug: i64,
    todo: i64,
    review: i64,
    done: i64,
}

fn setup(w: &mut World) -> Setup {
    w.project("WEB");
    Setup {
        bug: w.named("WEB", "types", "Bug"),
        todo: w.named("WEB", "statuses", "To Do"),
        review: w.named("WEB", "statuses", "In Review"),
        done: w.named("WEB", "statuses", "Done"),
    }
}

fn way(w: &mut World, kind: i64, from: Value, to: i64) -> Option<i64> {
    let config = w.config("WEB");
    let found = config["transitions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["typeId"] == kind && t["fromStatusId"] == from && t["toStatusId"] == to);
    found.map(|t| t["id"].as_i64().unwrap())
}

fn drop_way(w: &mut World, kind: i64, to: i64) {
    let id = way(w, kind, Value::Null, to).unwrap();
    assert_eq!(
        change(w, json!({"action": "removeTransition", "id": id})),
        200
    );
}

fn move_to(w: &mut World, issue: i64, status: i64) -> u16 {
    w.app
        .post(
            &format!("/issue/{issue}/move"),
            &json!({"statusId": status}),
        )
        .status
}

fn new_bug(w: &mut World, bug: i64) -> i64 {
    let made = w.send("/WEB/issues", json!({"typeId": bug, "summary": "Broken"}));
    made["id"].as_i64().unwrap()
}

#[test]
fn a_type_with_its_own_workflow_leaves_the_others_alone() {
    let mut w = World::new();
    let s = setup(&mut w);
    let task = w.issue("WEB", "Plain");
    let bug = new_bug(&mut w, s.bug);
    let own = json!({"action": "ownWorkflow", "typeId": s.bug, "own": true});
    assert_eq!(change(&mut w, own), 200);
    drop_way(&mut w, s.bug, s.done);
    let step = json!({"action": "addTransition", "name": "Close", "typeId": s.bug, "fromStatusId": s.review, "toStatusId": s.done});
    assert_eq!(change(&mut w, step), 200);

    assert_eq!(move_to(&mut w, bug, s.done), 422);
    let detail = w.read(&format!("/issue/{bug}"));
    let offered = detail["transitions"].as_array().unwrap();
    assert!(offered.iter().all(|t| t["toStatusId"] != s.done));
    assert_eq!(move_to(&mut w, bug, s.review), 200);
    assert_eq!(move_to(&mut w, bug, s.done), 200);
    assert_eq!(move_to(&mut w, task, s.done), 200);

    let shared = json!({"action": "ownWorkflow", "typeId": s.bug, "own": false});
    assert_eq!(change(&mut w, shared), 200);
    let other = new_bug(&mut w, s.bug);
    assert_eq!(move_to(&mut w, other, s.done), 200);
}

#[test]
fn an_issue_starts_in_the_workflow_of_its_type_and_finds_a_way_back_in() {
    let mut w = World::new();
    let s = setup(&mut w);
    let stray = new_bug(&mut w, s.bug);
    let own = json!({"action": "ownWorkflow", "typeId": s.bug, "own": true});
    assert_eq!(change(&mut w, own), 200);
    drop_way(&mut w, s.bug, s.todo);
    drop_way(&mut w, s.bug, s.done);
    let step = json!({"action": "addTransition", "name": "Close", "typeId": s.bug, "fromStatusId": s.review, "toStatusId": s.done});
    assert_eq!(change(&mut w, step), 200);

    let fresh = new_bug(&mut w, s.bug);
    let progress = w.named("WEB", "statuses", "In Progress");
    let detail = w.read(&format!("/issue/{fresh}"));
    assert_eq!(detail["issue"]["statusId"], progress);
    let refused = w.app.post(
        "/WEB/issues",
        &json!({"typeId": s.bug, "summary": "Nowhere", "statusId": s.todo}),
    );
    assert_eq!(refused.status, 422);
    assert_eq!(move_to(&mut w, stray, s.done), 200);
    assert_eq!(move_to(&mut w, stray, s.todo), 422);
}

#[test]
fn a_workflow_keeps_its_last_step_and_belongs_to_the_project() {
    let mut w = World::new();
    let s = setup(&mut w);
    let early =
        json!({"action": "addTransition", "name": "x", "typeId": s.bug, "toStatusId": s.done});
    assert_eq!(change(&mut w, early), 422);
    let own = json!({"action": "ownWorkflow", "typeId": s.bug, "own": true});
    assert_eq!(change(&mut w, own.clone()), 200);
    assert_eq!(change(&mut w, own.clone()), 200);
    let config = w.config("WEB");
    let held: Vec<i64> = config["transitions"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|t| t["typeId"] == s.bug)
        .map(|t| t["id"].as_i64().unwrap())
        .collect();
    assert_eq!(held.len(), 4);
    for (at, id) in held.iter().enumerate() {
        let wanted = if at == 3 { 422 } else { 200 };
        let body = json!({"action": "removeTransition", "id": id});
        assert_eq!(change(&mut w, body), wanted);
    }
    w.project("OPS");
    let foreign = w.named("OPS", "types", "Bug");
    let body = json!({"action": "ownWorkflow", "typeId": foreign, "own": true});
    assert_eq!(change(&mut w, body), 404);
    w.member("WEB", BEN, "member");
    w.act(BEN);
    assert_eq!(change(&mut w, own), 403);
}
