use crate::common::*;
use acloud::serde_json::{Value, json};

fn field(w: &mut World, key: &str, name: &str, kind: &str, options: Value) -> i64 {
    let add = json!({"action": "addField", "name": name, "kind": kind, "options": options});
    w.send(&format!("/{key}/config"), add);
    w.named(key, "fields", name)
}

fn put(w: &mut World, issue: i64, field: i64, value: Value) -> u16 {
    let values = json!({"values": {field.to_string(): value}});
    w.app.patch(&format!("/issue/{issue}"), &values).status
}

fn held(w: &mut World, issue: i64, field: i64) -> Value {
    w.read(&format!("/issue/{issue}"))["values"][field.to_string()].clone()
}

#[test]
fn a_field_can_hold_a_moment_several_people_an_address_or_a_paragraph() {
    let mut w = World::new();
    w.project("KIN");
    w.member("KIN", BEN, "member");
    let id = w.issue("KIN", "Rope");
    let start = field(&mut w, "KIN", "Tide", "moment", json!([]));
    let crew = field(&mut w, "KIN", "Crew", "people", json!([]));
    let page = field(&mut w, "KIN", "Page", "url", json!([]));
    let notes = field(&mut w, "KIN", "Notes", "paragraph", json!([]));
    for (field, wrong, right) in [
        (
            start,
            json!("2027-01-02 9 o'clock"),
            json!("2027-01-02T09:30"),
        ),
        (crew, json!("ben"), json!(["anna", "ben"])),
        (
            page,
            json!("javascript:alert(1)"),
            json!("https://harbour.example/a"),
        ),
        (notes, json!(7), json!("x".repeat(5000))),
    ] {
        assert_eq!(put(&mut w, id, field, wrong), 422);
        assert!(put(&mut w, id, field, right.clone()) < 300);
        assert_eq!(held(&mut w, id, field), right);
    }
    for query in [
        "Crew = ben",
        "Tide = 2027-01-02",
        "Tide >= \"2027-01-02 09:30\"",
        "Tide < 2027-01-03",
        "Page ~ harbour",
    ] {
        assert_eq!(w.found(query), ["KIN-1"], "{query}");
    }
    for query in [
        "Tide > 2027-01-02",
        "Tide < \"2027-01-02 09:30\"",
        "Crew = mia",
    ] {
        assert!(w.found(query).is_empty(), "{query}");
    }
}

#[test]
fn the_history_names_the_field_and_its_values() {
    let mut w = World::new();
    w.project("HIS");
    let id = w.issue("HIS", "Rope");
    let crew = field(&mut w, "HIS", "Crew", "people", json!([]));
    put(&mut w, id, crew, json!(["anna"]));
    put(&mut w, id, crew, json!(["anna"]));
    put(&mut w, id, crew, json!(["anna", "ben"]));
    let shown = w.read(&format!("/issue/{id}"));
    let told: Vec<_> = shown["activity"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|one| one["field"] == "own:Crew")
        .map(|one| (one["oldValue"].clone(), one["newValue"].clone()))
        .collect();
    assert_eq!(
        told,
        [
            (json!("Anna"), json!("Anna, Ben")),
            (Value::Null, json!("Anna"))
        ]
    );
}

#[test]
fn a_choice_takes_only_its_options_and_these_can_be_renamed_and_removed() {
    let mut w = World::new();
    w.project("OPT");
    let id = w.issue("OPT", "Rope");
    let other = w.issue("OPT", "Mast");
    let tide = field(
        &mut w,
        "OPT",
        "Tide",
        "select",
        json!(["High", "Low", "None"]),
    );
    let berth = field(
        &mut w,
        "OPT",
        "Berth",
        "multiselect",
        json!(["A", "B", "C"]),
    );
    assert_eq!(put(&mut w, id, tide, json!("Middle")), 422);
    put(&mut w, id, tide, json!("High"));
    put(&mut w, other, tide, json!("None"));
    put(&mut w, id, berth, json!(["A", "B", "C"]));
    put(&mut w, other, berth, json!(["C"]));
    let set =
        json!({"kind": "value", "argument": json!({"field": tide, "value": "High"}).to_string()});
    w.send(
        "/OPT/rules",
        json!({"name": "Tide", "event": "created", "steps": [{"actions": [set]}]}),
    );
    let edit = json!({"action": "editField", "id": tide, "name": "Water", "options": [
        {"name": "Low", "was": "High"}, {"name": "High", "was": "Low"}, {"name": "Slack"}]});
    w.send("/OPT/config", edit);
    let edit = json!({"action": "editField", "id": berth, "name": "Berth", "options": [
        {"name": "B", "was": "B"}, {"name": "Quay", "was": "A"}]});
    w.send("/OPT/config", edit);
    assert_eq!(held(&mut w, id, tide), "Low");
    assert_eq!(held(&mut w, other, tide), Value::Null);
    assert_eq!(held(&mut w, id, berth), json!(["Quay", "B"]));
    assert_eq!(held(&mut w, other, berth), Value::Null);
    let shown = w.config("OPT");
    assert_eq!(shown["fields"][0]["name"], "Water");
    assert_eq!(
        shown["fields"][0]["options"],
        json!(["Low", "High", "Slack"])
    );
    let third = w.issue("OPT", "Sail");
    w.app.run_jobs().unwrap();
    assert_eq!(held(&mut w, third, tide), "Low");
    let none = json!({"action": "editField", "id": tide, "name": "Water", "options": []});
    assert_eq!(w.app.post("/OPT/config", &none).status, 422);
}

#[test]
fn a_project_with_the_same_settings_follows_a_renamed_option() {
    let mut w = World::new();
    w.project("ONE");
    w.project("TWO");
    let tide = field(&mut w, "ONE", "Tide", "select", json!(["High", "Low"]));
    w.send("/TWO/config", json!({"action": "follow", "project": "ONE"}));
    let theirs = w.named("TWO", "fields", "Tide");
    let id = w.issue("TWO", "Rope");
    put(&mut w, id, theirs, json!("High"));
    let edit = json!({"action": "editField", "id": tide, "name": "Tide", "options": [
        {"name": "Flood", "was": "High"}, {"name": "Low", "was": "Low"}]});
    w.send("/ONE/config", edit);
    assert_eq!(held(&mut w, id, theirs), "Flood");
    let config = w.config("TWO");
    assert_eq!(config["fields"][0]["options"], json!(["Flood", "Low"]));
}
