use crate::common::*;
use acloud::serde_json::json;

const ADDRESS: &str = "ben@harbour.example";

fn harbour() -> World {
    let mut w = World::new();
    w.project("ADR");
    w.member("ADR", BEN, "member");
    w.app.stand_ins().confirm_address(BEN.0, ADDRESS);
    w
}

#[test]
fn a_search_finds_a_person_by_a_confirmed_address() {
    let mut w = harbour();
    let id = w.issue("ADR", "Rope");
    w.issue("ADR", "Mast");
    let answer = w
        .app
        .patch(&format!("/issue/{id}"), &json!({"assigneeId": BEN.0}));
    w.ok(answer);
    assert_eq!(w.found(&format!("assignee = \"{ADDRESS}\"")), ["ADR-1"]);
    assert_eq!(w.found("assignee = \"BEN@Harbour.example\""), ["ADR-1"]);
    assert!(w.found("assignee = \"mia@harbour.example\"").is_empty());
}

#[test]
fn what_runs_without_a_person_asks_for_the_name() {
    let mut w = harbour();
    let rule = json!({"name": "By address", "event": "created", "query": format!("assignee = \"{ADDRESS}\""),
        "steps": [{"actions": [{"kind": "flag"}]}]});
    let answer = w.app.post("/ADR/rules", &rule);
    assert_eq!(answer.status, 422);
    let said = String::from_utf8(answer.body).unwrap();
    assert!(said.contains("name of the person"), "{said}");
}

#[test]
fn members_are_found_and_files_are_matched_by_address() {
    let mut w = harbour();
    w.app
        .stand_ins()
        .confirm_address(MIA.0, "mia@harbour.example");
    let found = w.read("/ADR/candidates?q=mia@harbour.example");
    assert_eq!(found["people"][0]["id"], MIA.0);
    let sheet = format!("Summary,Assignee\nWinch,{ADDRESS}\nAnchor,mia@harbour.example\n");
    w.send("/ADR/import", json!({"csv": sheet, "statuses": false}));
    assert_eq!(w.found("assignee = ben"), ["ADR-1"]);
    assert_eq!(w.found("assignee is empty"), ["ADR-2"]);
}
