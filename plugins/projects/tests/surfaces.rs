#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use acloud::serde_json::{Value, json};
use common::*;
use projects::signals::{ITEM_CHANGED, ITEM_REMOVED, PROJECT_REMOVED};

#[test]
fn issues_import_from_csv_and_export_without_formula_injection() {
    let mut w = World::new();
    w.project("CSV");
    w.issue("CSV", "Existing issue");
    let file = "Summary,Type,Priority,Labels,Points,Due\n\
                Plan the launch,Story,high,\"alpha beta\",3,2027-01-15\n\
                =HYPERLINK(\"http://evil\"),Task,,,,\n\
                ,Task,,,,\n\
                Broken type,Dragon,,,,\n";
    let imported = w.send("/CSV/import", json!({"csv": file}));
    assert_eq!(imported["created"], 2);
    assert_eq!(imported["failed"].as_array().unwrap().len(), 2);
    w.act(BEN);
    assert_eq!(w.app.post("/CSV/import", &json!({"csv": file})).status, 404);
    assert_eq!(
        String::from_utf8(w.get("/export?q=project%20%3D%20CSV").body)
            .unwrap()
            .lines()
            .count(),
        1
    );
    w.act(ANNA);
    let text = String::from_utf8(w.get("/export?q=project%20%3D%20CSV").body).unwrap();
    assert!(text.starts_with("Key,Type,Summary,Status,Priority,Assignee,Labels,Points,Due"));
    assert!(text.contains("Plan the launch"));
    assert!(text.contains("'=HYPERLINK"));
    assert!(!text.contains(",=HYPERLINK"));
}

#[test]
fn an_import_takes_descriptions_and_epics() {
    let mut w = World::new();
    w.project("CSV");
    let file = "Type,Summary,Description\nEpic,Harbour,\"First line\n\nThird line\"\n";
    let imported = w.send("/CSV/import", json!({"csv": file}));
    assert_eq!(
        (&imported["created"], &imported["failed"]),
        (&json!(1), &json!([]))
    );
    assert_eq!(w.found("description ~ third AND type = Epic"), ["CSV-1"]);
    let detail = w.read("/CSV/issues/CSV-1");
    assert_eq!(
        detail["description"]["content"].as_array().unwrap().len(),
        3
    );
}

fn add_rules(w: &mut World, done: i64) {
    for rule in [
        json!({"name": "Triage", "event": "created", "action": "label", "argument": "triage"}),
        json!({"name": "Urgent", "event": "created", "action": "priority", "argument": "5"}),
        json!({"name": "Thanks", "event": "moved", "toStatusId": done, "action": "comment", "argument": "Shipped, thank you"}),
    ] {
        w.send("/AUTO/rules", rule);
    }
}

#[test]
fn rules_act_on_created_and_moved_issues_and_only_administrators_manage_them() {
    let mut w = World::new();
    w.project("AUTO");
    w.member("AUTO", BEN, "member");
    let done = w.named("AUTO", "statuses", "Done");
    add_rules(&mut w, done);
    let bad = json!({"name": "Bad", "event": "created", "action": "priority", "argument": "9"});
    assert_eq!(w.app.post("/AUTO/rules", &bad).status, 422);
    w.act(BEN);
    assert_eq!(w.get("/AUTO/rules").status, 403);
    let id = w.issue("AUTO", "Fix the roof");
    w.app.run_jobs().unwrap();
    let issue = w.read(&format!("/issue/{id}"))["issue"].clone();
    assert_eq!(issue["labels"], json!(["triage"]));
    assert_eq!(issue["priority"], 5);
    w.send(&format!("/issue/{id}/move"), json!({"statusId": done}));
    w.app.run_jobs().unwrap();
    let detail = w.read(&format!("/issue/{id}"));
    assert_eq!(detail["comments"][0]["bodyText"], "Shipped, thank you");
}

#[test]
fn a_rule_stops_when_its_creator_loses_the_right() {
    let mut w = World::new();
    w.project("AUTO");
    w.member("AUTO", BEN, "admin");
    let done = w.named("AUTO", "statuses", "Done");
    add_rules(&mut w, done);
    w.act(BEN);
    let members = w.read("/AUTO/members");
    let anna = members
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["userId"] == "anna")
        .unwrap()["id"]
        .as_i64()
        .unwrap();
    let response = w.app.delete(&format!("/AUTO/members/{anna}"));
    w.ok(response);
    let id = w.issue("AUTO", "Later");
    w.app.run_jobs().unwrap();
    assert_eq!(
        w.read(&format!("/issue/{id}"))["issue"]["labels"],
        json!([])
    );
}

#[test]
fn a_dashboard_shows_gadgets_over_the_issues_the_user_can_see() {
    let mut w = World::new();
    w.project("DASH");
    w.issue("DASH", "Count me");
    w.issue("DASH", "Count me too");
    w.send(
        "/dashboard/gadgets",
        json!({"title": "All issues", "kind": "list", "query": ""}),
    );
    let counted = w.send(
        "/dashboard/gadgets",
        json!({"title": "By status", "kind": "count", "query": "project = DASH", "groupBy": "status"}),
    );
    let shown = w.read("/dashboard");
    assert_eq!(shown[0]["total"], 2);
    assert_eq!(shown[1]["buckets"], json!([{"label": "To Do", "count": 2}]));
    let gadget = counted["id"].as_i64().unwrap();
    w.act(BEN);
    assert_eq!(w.read("/dashboard"), json!([]));
    assert_eq!(
        w.app.delete(&format!("/dashboard/gadgets/{gadget}")).status,
        404
    );
    w.send(
        "/dashboard/gadgets",
        json!({"title": "Mine", "kind": "list", "query": ""}),
    );
    assert_eq!(w.read("/dashboard")[0]["total"], 0);
}

#[test]
fn events_search_entries_and_notifications_follow_the_issue() {
    let mut w = World::new();
    w.project("EVT");
    w.member("EVT", BEN, "member");
    let id = w.issue("EVT", "Watch me");
    let response = w
        .app
        .patch(&format!("/issue/{id}"), &json!({"assigneeId": "ben"}));
    w.ok(response);
    {
        let held = w.app.stand_ins();
        let names: Vec<_> = held.events.iter().map(|e| format!("{e:?}")).collect();
        assert!(
            names.iter().any(|e| e.contains(ITEM_CHANGED.name())),
            "{names:?}"
        );
        assert!(
            held.notifications
                .iter()
                .any(|(to, _)| to.contains(&"ben".to_owned()))
        );
    }
    let batch = w.app.search_entries(None, 10).unwrap();
    assert_eq!(batch.entries.len(), 1);
    let response = w.app.delete(&format!("/issue/{id}"));
    w.ok(response);
    let response = w.app.delete("/EVT");
    w.ok(response);
    let held = w.app.stand_ins();
    let names: Vec<_> = held.events.iter().map(|e| format!("{e:?}")).collect();
    for event in [ITEM_REMOVED.name(), PROJECT_REMOVED.name()] {
        assert!(
            names.iter().any(|e| e.contains(event)),
            "{event}: {names:?}"
        );
    }
}

#[test]
fn a_removed_person_is_forgotten() {
    let mut w = World::new();
    w.project("GONE");
    w.member("GONE", BEN, "member");
    let id = w.issue("GONE", "Assigned");
    let response = w
        .app
        .patch(&format!("/issue/{id}"), &json!({"assigneeId": "ben"}));
    w.ok(response);
    w.app
        .deliver(acloud::events::platform::PERSON_REMOVED, "ben")
        .unwrap();
    assert_eq!(
        w.read(&format!("/issue/{id}"))["issue"]["assigneeId"],
        Value::Null
    );
}

#[test]
fn reminders_go_out_once_for_issues_that_are_due() {
    let mut w = World::new();
    w.project("DUE");
    let id = w.issue("DUE", "Soon");
    let response = w.app.patch(
        &format!("/issue/{id}"),
        &json!({"assigneeId": "anna", "dueDate": "2020-01-01"}),
    );
    w.ok(response);
    let before = w.app.stand_ins().notifications.len();
    w.app.run_job("remind_due", "null").unwrap();
    w.app.run_job("remind_due", "null").unwrap();
    assert_eq!(w.app.stand_ins().notifications.len(), before + 1);
}
