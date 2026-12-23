#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use acloud::serde_json::json;
use common::*;

#[test]
fn a_copy_takes_the_fields_the_links_and_the_subtasks() {
    let mut w = World::new();
    w.project("WEB");
    let one = w.issue("WEB", "Seats on deck");
    let other = w.issue("WEB", "Ticket print");
    let subtask = w.named("WEB", "types", "Subtask");
    w.send(
        "/WEB/issues",
        json!({"typeId": subtask, "summary": "Draw", "parentId": one}),
    );
    let patched = w.app.patch(
        &format!("/issue/{one}"),
        &json!({"priority": 5, "points": 8, "labels": ["ui"], "originalEstimate": 60}),
    );
    w.ok(patched);
    w.send(
        &format!("/issue/{one}/links"),
        json!({"kind": "blocks", "issue": "WEB-2"}),
    );
    let copy = w.send(
        &format!("/issue/{one}/copy"),
        json!({"summary": "Seats again", "subtasks": true, "links": true}),
    );
    let detail = w.read(&format!("/issue/{}", copy["id"]));
    assert_eq!(detail["issue"]["summary"], "Seats again");
    assert_eq!(detail["issue"]["priority"], 5);
    assert_eq!(detail["originalEstimate"], 60);
    assert_eq!(detail["subtasks"].as_array().unwrap().len(), 1);
    let links = detail["links"].as_array().unwrap();
    assert!(
        links
            .iter()
            .any(|l| l["kind"] == "clones" && l["other"] == "WEB-1")
    );
    assert!(
        links
            .iter()
            .any(|l| l["kind"] == "blocks" && l["other"] == "WEB-2")
    );
    assert_ne!(copy["id"], json!(other));
}

#[test]
fn an_issue_moves_to_another_project_and_answers_to_its_old_key() {
    let mut w = World::new();
    w.project("WEB");
    w.project("OPS");
    let one = w.issue("WEB", "Move me");
    let subtask = w.named("WEB", "types", "Subtask");
    let child = w.send(
        "/WEB/issues",
        json!({"typeId": subtask, "summary": "With me", "parentId": one}),
    );
    let alone = w.app.post(
        &format!("/issue/{}/project", child["id"]),
        &json!({"project": "OPS"}),
    );
    assert_eq!(alone.status, 422);
    let moved = w.send(&format!("/issue/{one}/project"), json!({"project": "OPS"}));
    assert_eq!(moved["key"], "OPS-1");
    assert_eq!(moved["id"], json!(one));
    let detail = w.read(&format!("/issue/{one}"));
    assert_eq!(detail["issue"]["projectKey"], "OPS");
    assert_eq!(detail["subtasks"][0]["key"], "OPS-2");
    assert_eq!(
        detail["issue"]["statusId"],
        json!(w.named("OPS", "statuses", "To Do"))
    );
    assert_eq!(w.read("/WEB/issues")["total"], 0);
    let newer = w.issue("WEB", "Points to the old key");
    let sent = w.send(
        &format!("/issue/{newer}/links"),
        json!({"kind": "relates", "issue": "WEB-1"}),
    );
    assert_eq!(sent["links"][0]["other"], "OPS-1");
}

#[test]
fn nobody_moves_an_issue_into_a_project_they_cannot_edit() {
    let mut w = World::new();
    w.project("WEB");
    w.member("WEB", BEN, "member");
    w.project("OPS");
    let one = w.issue("WEB", "Stay");
    w.act(BEN);
    let hidden = w
        .app
        .post(&format!("/issue/{one}/project"), &json!({"project": "OPS"}));
    assert_eq!(hidden.status, 404);
    w.act(ANNA);
    w.member("OPS", BEN, "viewer");
    w.act(BEN);
    let read_only = w
        .app
        .post(&format!("/issue/{one}/project"), &json!({"project": "OPS"}));
    assert_eq!(read_only.status, 403);
}

#[test]
fn people_vote_once_and_may_take_it_back() {
    let mut w = World::new();
    w.project("WEB");
    w.member("WEB", BEN, "viewer");
    let one = w.issue("WEB", "Popular");
    for _ in 0..2 {
        w.put(&format!("/issue/{one}/vote"), json!({"voted": true}));
    }
    w.act(BEN);
    let seen = w.put(&format!("/issue/{one}/vote"), json!({"voted": true}));
    assert_eq!((&seen["votes"], &seen["voted"]), (&json!(2), &json!(true)));
    let seen = w.put(&format!("/issue/{one}/vote"), json!({"voted": false}));
    assert_eq!((&seen["votes"], &seen["voted"]), (&json!(1), &json!(false)));
}

#[test]
fn an_issue_with_subtasks_keeps_its_level() {
    let mut w = World::new();
    w.project("WEB");
    let one = w.issue("WEB", "Parent");
    let two = w.issue("WEB", "Other");
    let subtask = w.named("WEB", "types", "Subtask");
    let into = json!({"typeId": subtask, "parentId": two});
    let turned = w.app.patch(&format!("/issue/{one}"), &into);
    assert_eq!(w.ok(turned)["issue"]["parentKey"], "WEB-2");
    let refused = w
        .app
        .patch(&format!("/issue/{two}"), &json!({"typeId": subtask}));
    assert_eq!(refused.status, 422);
}

#[test]
fn a_copy_takes_its_own_files_and_the_comments_its_maker_may_read() {
    let mut w = World::new();
    w.project("WEB");
    w.member("WEB", BEN, "member");
    let one = w.issue("WEB", "Seats on deck");
    w.app
        .stand_ins()
        .attach("plan.png", "image/png", b"generated");
    let back = json!({"back": "/WEB/issues/WEB-1"});
    let address = format!("/issues/{one}/attachments");
    w.app.visit(acloud::http::Method::Post, &address, &back);
    let comments = format!("/issue/{one}/comments");
    let made = w.send(&comments, json!({"body": doc("Twelve rows")}));
    let first = &made["comments"][0]["id"];
    let answers = format!("/comment/{first}/answers");
    w.send(&answers, json!({"body": doc("Eleven")}));
    w.send(
        &comments,
        json!({"body": doc("For the chiefs"), "audience": 3}),
    );

    w.act(BEN);
    let copy = w.send(
        &format!("/issue/{one}/copy"),
        json!({"summary": "Seats again", "files": true, "comments": true}),
    );
    w.act(ANNA);
    let copied = w.read(&format!("/issue/{}", copy["id"]));
    let said = copied["comments"].as_array().unwrap();
    assert_eq!(said.len(), 2, "what Ben cannot read is not copied");
    assert_eq!(said[1]["answersId"], said[0]["id"]);
    assert_eq!(said[0]["authorName"], made["comments"][0]["authorName"]);

    let of = |w: &mut World, id: &acloud::serde_json::Value| {
        w.read(&format!("/issue/{id}"))["attachments"][0]["id"].clone()
    };
    let (old, new) = (of(&mut w, &json!(one)), of(&mut w, &copy["id"]));
    let gone = w.app.delete(&format!("/attachment/{old}"));
    assert!(gone.status < 300);
    let kept = w.get(&format!("/attachment/{new}"));
    assert_eq!(kept.status, 200, "the copy has a file of its own");
}
