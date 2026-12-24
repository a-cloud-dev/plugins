use crate::common::*;
use acloud::serde_json::{Value, json};

fn config(w: &mut World, key: &str, body: Value) {
    let answer = w.app.post(&format!("/{key}/config"), &body);
    w.ok(answer);
}

fn whole(w: &mut World, key: &str) -> String {
    let address = format!("/export?fields=all&q=project%20%3D%20{key}");
    String::from_utf8(w.get(&address).body).unwrap()
}

fn written(words: &str) -> Value {
    json!({"type": "doc", "content": [
        {"type": "heading", "attrs": {"level": 2}, "content": [{"type": "text", "text": "Steps"}]},
        {"type": "paragraph", "content": [
            {"type": "text", "text": words, "marks": [{"type": "bold"}]},
            {"type": "text", "text": " and more"}
        ]}
    ]})
}

fn filled(w: &mut World) {
    w.project("OUT");
    w.member("OUT", BEN, "member");
    config(w, "OUT", json!({"action": "addVersion", "name": "1.0"}));
    config(w, "OUT", json!({"action": "addVersion", "name": "1.1"}));
    config(w, "OUT", json!({"action": "addComponent", "name": "Quay"}));
    config(
        w,
        "OUT",
        json!({"action": "addField", "name": "Berth", "kind": "text", "options": []}),
    );
    let field = w.named("OUT", "fields", "Berth");
    let (one, two) = (
        w.named("OUT", "versions", "1.0"),
        w.named("OUT", "versions", "1.1"),
    );
    let quay = w.named("OUT", "components", "Quay");
    let epic = w.named("OUT", "types", "Epic");
    let epic = w.send("/OUT/issues", json!({"typeId": epic, "summary": "Harbour"}));
    let id = w.issue("OUT", "Paint the pier");
    let other = w.issue("OUT", "=1+1; \"quoted\", twice");
    let body = json!({
        "assigneeId": BEN.0, "priority": 5, "labels": ["red", "blue"], "points": 2.5,
        "startDate": "2026-03-01", "dueDate": "2026-03-20", "parentId": epic["id"],
        "originalEstimate": 120, "remainingEstimate": 200, "description": written("Two coats"),
        "componentIds": [quay], "versionIds": [one, two], "affectedIds": [one],
        "values": {field.to_string(): "North"},
    });
    let answer = w.app.patch(&format!("/issue/{id}"), &body);
    w.ok(answer);
    let done = w.named("OUT", "statuses", "Done");
    w.send(&format!("/issue/{other}/move"), json!({"statusId": done}));
    let ended = json!({"resolution": "Duplicate"});
    let answer = w.app.patch(&format!("/issue/{other}"), &ended);
    w.ok(answer);
    w.send(
        &format!("/issue/{id}/links"),
        json!({"kind": "blocks", "issue": "OUT-3"}),
    );
    w.send(
        &format!("/issue/{id}/comments"),
        json!({"body": written("Looks good")}),
    );
    let secret = json!({"body": written("Only for us"), "audience": 3});
    w.send(&format!("/issue/{id}/comments"), secret);
    let time = json!({"minutes": 90, "workedOn": "2026-03-10", "note": "first; coat"});
    w.send(&format!("/issue/{id}/worklogs"), time);
}

#[test]
fn all_fields_leave_in_one_file_and_come_back_from_it() {
    let mut w = World::new();
    filled(&mut w);
    let file = whole(&mut w, "OUT");
    assert!(file.contains("'=1+1; \"\"quoted\"\", twice"), "{file}");
    assert!(!file.contains("Only for us"), "{file}");
    assert_eq!(file.matches(",Labels").count(), 2);
    w.project("BCK");
    w.member("BCK", BEN, "member");
    let columns = json!([{"title": "Custom field (Berth)", "field": "own"}]);
    let body = json!({"csv": file, "statuses": true, "columns": columns});
    let imported = w.send("/BCK/import", body);
    assert_eq!(
        (&imported["created"], &imported["failed"]),
        (&json!(3), &json!([])),
        "{imported}"
    );
    let found = w.found("assignee = ben AND priority = Highest AND labels = red AND labels = blue AND points = 2.5 AND start = 2026-03-01 AND due = 2026-03-20 AND component = Quay AND fixVersion = \"1.0\" AND fixVersion = \"1.1\" AND affectedVersion = \"1.0\" AND Berth = North AND project = BCK");
    assert_eq!(found, ["BCK-2"]);
    assert_eq!(w.found("parent = BCK-1"), ["BCK-2"]);
    assert_eq!(
        w.found("project = BCK AND resolution = Duplicate"),
        ["BCK-3"]
    );
    same_details(&mut w);
}

fn same_details(w: &mut World) {
    let detail = w.read("/BCK/issues/BCK-2");
    assert_eq!(detail["originalEstimate"], 120);
    assert_eq!(detail["remainingEstimate"], 110);
    assert_eq!(detail["timeSpent"], 90);
    assert_eq!(detail["worklogs"][0]["note"], "first; coat");
    assert_eq!(
        detail["description"]["content"],
        written("Two coats")["content"]
    );
    assert_eq!(detail["links"][0]["other"], "BCK-3");
    let said = detail["comments"][0]["bodyText"].as_str().unwrap();
    assert!(said.contains("Looks good"), "{said}");
    assert_eq!(
        w.read("/BCK/issues/BCK-3")["issue"]["summary"],
        "=1+1; \"quoted\", twice"
    );
}

#[test]
fn a_file_with_all_fields_names_only_what_the_person_may_see() {
    let mut w = World::new();
    filled(&mut w);
    w.project("SEC");
    let hidden = w.issue("SEC", "Hidden");
    let id = w.found("summary ~ pier").len();
    assert_eq!(id, 1);
    let from = w.read("/OUT/issues/OUT-2")["issue"]["id"].as_i64().unwrap();
    w.send(
        &format!("/issue/{from}/links"),
        json!({"kind": "relates", "issue": "SEC-1"}),
    );
    assert!(hidden > 0 && whole(&mut w, "OUT").contains("SEC-1"));
    w.act(BEN);
    let file = whole(&mut w, "OUT");
    assert!(
        file.contains("Paint the pier") && !file.contains("SEC-1"),
        "{file}"
    );
    assert_eq!(whole(&mut w, "SEC").lines().count(), 1);
}
