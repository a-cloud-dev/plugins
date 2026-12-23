#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use acloud::serde_json::{Value, json};
use common::{ANNA, World};

fn said(w: &mut World, method: &str, address: &str, body: Value) -> (u16, String) {
    let answer = match method {
        "patch" => w.app.patch(address, &body),
        _ => w.app.post(address, &body),
    };
    (answer.status, String::from_utf8(answer.body).unwrap())
}

#[test]
fn a_type_names_its_fields_and_brings_a_template() {
    let mut w = World::new();
    w.act(ANNA);
    w.project("LAY");
    w.send(
        "/LAY/config",
        json!({"action": "addField", "name": "Berth", "kind": "text"}),
    );
    let berth = w.named("LAY", "fields", "Berth");
    let bug = w.named("LAY", "types", "Bug");
    let own = format!("field:{berth}");
    let template = json!({"type": "doc", "content": [{"type": "paragraph", "content": [{"type": "text", "text": "Steps:"}]}]});
    let edit = |needs: Value, hidden: Value| json!({"action": "editType", "id": bug, "name": "Fault", "layout": {"needs": needs, "hidden": hidden, "template": template}});
    let both = said(
        &mut w,
        "post",
        "/LAY/config",
        edit(json!(["points"]), json!(["points"])),
    );
    assert_eq!(both.0, 422);
    assert!(both.1.contains("Story points cannot be needed and hidden"));
    let later = edit(json!(["children"]), json!([]));
    assert_eq!(said(&mut w, "post", "/LAY/config", later).0, 422);
    w.send(
        "/LAY/config",
        edit(json!([own, "dueDate"]), json!(["points"])),
    );
    let config = w.config("LAY");
    let kinds = config["types"].as_array().unwrap();
    let fault = kinds.iter().find(|kind| kind["name"] == "Fault").unwrap();
    assert_eq!(fault["layout"]["hidden"], json!(["points"]));
    assert_eq!(fault["layout"]["template"], template);

    let draft = json!({"typeId": bug, "summary": "Lamp is dark"});
    let refused = said(&mut w, "post", "/LAY/issues", draft);
    assert_eq!(refused.0, 422);
    assert!(
        refused.1.contains("Needed first: Due date, Berth."),
        "{refused:?}"
    );
    assert!(w.found("project = LAY").is_empty());
    let full = json!({"typeId": bug, "summary": "Lamp is dark", "dueDate": "2027-02-01", "values": {berth.to_string(): "North 4"}});
    let id = w.send("/LAY/issues", full)["id"].as_i64().unwrap();
    let address = format!("/issue/{id}");
    assert_eq!(
        w.read(&address)["values"][berth.to_string()],
        json!("North 4")
    );
    let emptied = said(&mut w, "patch", &address, json!({"dueDate": null}));
    assert!(emptied.1.contains("Needed first: Due date."), "{emptied:?}");
    assert_eq!(w.read(&address)["issue"]["dueDate"], json!("2027-02-01"));
}

#[test]
fn an_older_issue_without_a_needed_field_can_still_be_changed() {
    let mut w = World::new();
    w.act(ANNA);
    w.project("OLD");
    let id = w.issue("OLD", "Paint the pier");
    let task = w.named("OLD", "types", "Task");
    w.send(
        "/OLD/config",
        json!({"action": "editType", "id": task, "name": "Task", "layout": {"needs": ["labels"]}}),
    );
    let address = format!("/issue/{id}");
    let change = json!({"summary": "Paint the long pier"});
    assert_eq!(said(&mut w, "patch", &address, change).0, 200);
    let labels = json!({"labels": ["calm"]});
    assert_eq!(said(&mut w, "patch", &address, labels).0, 200);
    let none = json!({"labels": []});
    assert_eq!(said(&mut w, "patch", &address, none).0, 422);
}

#[test]
fn a_new_issue_begins_with_the_values_of_its_type_unless_told_otherwise() {
    let mut w = World::new();
    w.project("BEG");
    w.member("BEG", common::BEN, "member");
    let task = w.named("BEG", "types", "Task");
    let edit = |start: Value| json!({"action": "editType", "id": task, "name": "Task", "layout": {"start": start}});
    let wrong = edit(json!({"assignee": "ben"}));
    assert_eq!(said(&mut w, "post", "/BEG/config", wrong).0, 422);
    let start = json!({"priority": 4, "assignee": "lead", "labels": ["inbox"]});
    w.send("/BEG/config", edit(start));
    w.act(common::BEN);
    let plain = json!({"typeId": task, "summary": "Lamp is dark"});
    let made = w.send("/BEG/issues", plain)["id"].clone();
    let issue = w.read(&format!("/issue/{made}"))["issue"].clone();
    assert_eq!(
        (&issue["priority"], &issue["assigneeId"], &issue["labels"]),
        (&json!(4), &json!("anna"), &json!(["inbox"]))
    );
    let told = json!({"typeId": task, "summary": "Lamp is out", "priority": 1, "assigneeId": null});
    let made = w.send("/BEG/issues", told)["id"].clone();
    let issue = w.read(&format!("/issue/{made}"))["issue"].clone();
    assert_eq!(
        (&issue["priority"], &issue["assigneeId"]),
        (&json!(1), &Value::Null)
    );
}

#[test]
fn a_new_issue_begins_with_the_values_of_own_fields_and_a_person_may_empty_them() {
    let mut w = World::new();
    w.project("BEG");
    let field = json!({"action": "addField", "name": "Berth", "kind": "text", "options": []});
    w.send("/BEG/config", field);
    let berth = w.named("BEG", "fields", "Berth").to_string();
    let task = w.named("BEG", "types", "Task");
    let edit = |value: Value| json!({"action": "editType", "id": task, "name": "Task", "layout": {"start": {"values": {berth.clone(): value}}}});
    assert_eq!(said(&mut w, "post", "/BEG/config", edit(json!(7))).0, 422);
    w.send("/BEG/config", edit(json!("North")));
    let mut begins = |draft: Value| {
        let made = w.send("/BEG/issues", draft)["id"].clone();
        w.read(&format!("/issue/{made}"))["values"][&berth].clone()
    };
    let plain = json!({"typeId": task, "summary": "Lamp"});
    assert_eq!(begins(plain), "North");
    let told = json!({"typeId": task, "summary": "Lamp", "values": {berth.clone(): "South"}});
    assert_eq!(begins(told), "South");
    let emptied = json!({"typeId": task, "summary": "Lamp", "values": {berth.clone(): null}});
    assert_eq!(begins(emptied), Value::Null);
}
